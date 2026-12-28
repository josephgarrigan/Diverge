//! The relayed requests one connection read, handed on in the order it
//! read them.

use std::collections::HashMap;
use std::sync::Arc;

use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use serde::Deserialize;
use tokio::sync::{Mutex, oneshot};

use crate::civilization::Civilization;
use crate::civilizations::{self, Fail};
use crate::pool::Picked;
use crate::store::civilizations::Record;

/// The relayed requests one connection read, a line for each civilization
/// their relays name first, each handed on in the order it was read.
/// One per connection the civilization serves, whoever is at the other end:
/// a client, a container, another civilization relaying on. The order an
/// agent takes its messages in is the order the civilization that has it
/// read them, and that civilization reads what is relayed to it in the
/// order each civilization before it handed it on; so each keeps the order
/// it read its requests in, and none looks at what a request asks.
/// The rules:
///
/// 1. **A place as it is read.** A request that carries a relay is
///    given its place in the line of the civilization its relay names first
///    by whatever reads it off the connection, before the next is
///    read there: [`place`](Self::place). Nothing else has one.
/// 2. **Handed on in its turn.** Whatever it waits for before it is
///    sent — its caller judged, a connection picked — it waits for
///    beside every other, and its request is put on a connection only
///    once every request placed before it in its line has been put on
///    one, or let go: [`Place::turn`]. A request refused, failed or
///    dropped gives up its turn only once its turn has come, so the
///    line never runs ahead of it.
/// 3. **On the connection the line rides, while it rides one.** The
///    next civilization reads one connection in the order it was written,
///    and two connections in no order between them; so while any
///    request of the line sent on a connection is unanswered, the
///    next is sent on that same connection, wherever it is still
///    open: [`Place::pick`]. A line with nothing unanswered is sent on
///    whichever connection the pool gives: the next civilization has read
///    everything before it.
/// 4. **Answered** is the next civilization's first frame of the request, or
///    its end: by then the next civilization has read it, and put any
///    message it carries in its agent's order.
/// 5. **One line never waits on another.** Requests for another
///    civilization, and those another connection read, are in lines of
///    their own, and nothing of one is waited for by another.
#[derive(Default)]
pub struct Relays {
    /// The lines, by the civilization each goes to first.
    lines: Mutex<HashMap<CivilizationId, Arc<Mutex<Line>>>>,
}

/// One line: rules 2 and 3.
#[derive(Default)]
struct Line {
    /// The turn of the request placed last, which the next one placed
    /// waits for.
    last: Option<oneshot::Receiver<()>>,
    /// The connection the line rides, and how many of its requests
    /// sent there are unanswered.
    riding: Option<Riding>,
}

/// Rule 3.
struct Riding {
    /// The connection, by its number in the pool.
    connection: u64,
    /// The line's requests sent on it and not yet answered.
    unanswered: usize,
}

/// What rule 1 reads of a request: the relay alone.
#[derive(Deserialize)]
struct Relayed {
    relay: Option<Vec<CivilizationId>>,
}

impl Relays {
    /// Rule 1: the place of the request in `payload` — a tag, then a
    /// JSON object — in the line of the first civilization its relay names;
    /// `None` for a request that carries no relay, or none
    /// [`peel`](super::peel) would read.
    pub async fn place(&self, payload: &[u8]) -> Option<Place> {
        let (_, body) = payload.split_first()?;
        let relayed: Relayed = serde_json::from_slice(body).ok()?;
        let first = relayed.relay?.into_iter().next()?;
        let line = Arc::clone(self.lines.lock().await.entry(first).or_default());
        let (mine, next) = oneshot::channel();
        let before = line.lock().await.last.replace(next);
        Some(Place { line, before, mine: Some(mine), sent_on: None })
    }
}

/// One relayed request's place in its line, carried from the moment it
/// is read until it is answered or let go.
pub struct Place {
    /// Its line.
    line: Arc<Mutex<Line>>,
    /// The turn before its own: rule 2.
    before: Option<oneshot::Receiver<()>>,
    /// Its own turn, given to the next once it is sent or let go.
    mine: Option<oneshot::Sender<()>>,
    /// The connection it was sent on, until it is answered: rule 3.
    sent_on: Option<u64>,
}

impl Place {
    /// Rule 2: wait until every request placed before this one in its
    /// line has been sent, or let go.
    pub async fn turn(&mut self) {
        if let Some(before) = self.before.take() {
            // Given or dropped, either is the turn.
            let _ = before.await;
        }
    }

    /// Rule 3, in its turn: the connection the line rides while it has
    /// a request unanswered there, else the one the pool gives for the
    /// record's civilization.
    pub async fn pick(&mut self, civilization: &Arc<Civilization>, record: &Record) -> Result<Picked, Fail> {
        let mut line = self.line.lock().await;
        if let Some(riding) = line.riding.as_mut().filter(|riding| riding.unanswered > 0) {
            if let Some(picked) = civilizations::pick_number(civilization, record, riding.connection).await {
                riding.unanswered += 1;
                self.sent_on = Some(riding.connection);
                return Ok(picked);
            }
        }
        let picked = civilizations::pick(civilization, record).await?;
        line.riding = Some(Riding { connection: picked.connection(), unanswered: 1 });
        self.sent_on = Some(picked.connection());
        Ok(picked)
    }

    /// Rule 2: the request is on its connection, and the next in its
    /// line may go.
    pub fn sent(&mut self) {
        if let Some(mine) = self.mine.take() {
            let _ = mine.send(());
        }
    }

    /// Rule 4: the next civilization has read the request.
    pub async fn answered(&mut self) {
        if let Some(connection) = self.sent_on.take() {
            unanswered(&self.line, connection).await;
        }
    }
}

/// One fewer of the line's requests unanswered on `connection`, where
/// the line still rides it.
async fn unanswered(line: &Mutex<Line>, connection: u64) {
    if let Some(riding) = line.lock().await.riding.as_mut().filter(|riding| riding.connection == connection) {
        riding.unanswered = riding.unanswered.saturating_sub(1);
    }
}

/// A place let go — refused, failed, or its task ended — gives up its
/// turn once its turn has come, and counts itself answered: rules 2
/// and 4, on a task of its own, since a drop cannot wait.
impl Drop for Place {
    fn drop(&mut self) {
        let (before, mine, sent_on) = (self.before.take(), self.mine.take(), self.sent_on.take());
        if mine.is_none() && sent_on.is_none() {
            return;
        }
        let line = Arc::clone(&self.line);
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        runtime.spawn(async move {
            if let Some(before) = before {
                let _ = before.await;
            }
            if let Some(mine) = mine {
                let _ = mine.send(());
            }
            if let Some(connection) = sent_on {
                unanswered(&line, connection).await;
            }
        });
    }
}
