//! The relayed messages the civilization read, each sender's handed on
//! in the order it read them.

use std::collections::HashMap;
use std::sync::Arc;

use diverge_sdk::civilization::endpoints::agents::message::client::request::Addressee;
use diverge_sdk::civilization::endpoints::civilizations::CivilizationId;
use tokio::sync::{Mutex, oneshot};

use crate::civilization::Civilization;
use crate::civilizations::{self, Fail};
use crate::commands::Commander;
use crate::pool::Picked;
use crate::store::civilizations::Record;

/// The relayed messages the civilization read, a line for each sender and
/// each civilization its messages' relays name first, each handed on in
/// the order it was read, whichever of the sender's connections it was
/// read on. One per civilization, in [`Live`](crate::civilization::Live).
/// The sender is whoever this civilization serves: an account, an agent
/// or a tool, another civilization relaying on being the account it is
/// here. An agent takes one sender's messages in the order the
/// civilization that has it read them, and that civilization reads what is
/// relayed to it in the order each civilization before it handed it on;
/// so each keeps the order it read them in. Only an agent's messages are
/// promised an order, so only they have a line: every other request is
/// handed on as soon as it is authorized, and waits for no message.
/// The rules:
///
/// 1. **A place as it is read.** An `agents message` that carries a
///    relay is given its place in the line of its sender and the
///    civilization its relay names first by whatever reads it off a
///    connection, before the next is read there: [`place`](Self::place).
///    Nothing else has one. The line is the civilization's and not one
///    agent's, since only the civilization that has the agent knows when
///    two ways of naming one are the same agent's.
/// 2. **Handed on in its turn.** Whatever it waits for before it is
///    sent — its caller's authorizer asked, a connection picked — it waits for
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
/// 5. **One line never waits on another.** Messages for another
///    civilization, and those of another sender, are in lines of
///    their own, and nothing of one is waited for by another.
/// 6. **Reading waits for none of it.** A place is given under locks held
///    for no wait, so a connection a message is read on goes on to its
///    next request at once, whatever the line is waiting for.
/// 7. **A line is gone with its last.** A line no place is in is
///    forgotten: everything of it was sent and answered, or let go, so
///    one begun anew has nothing to keep behind.
#[derive(Default)]
pub struct Relays {
    /// The lines, by the sender and the civilization each goes to first.
    lines: Mutex<HashMap<Key, Arc<Line>>>,
}

/// Whose a line is, and where it goes first.
type Key = (Commander, CivilizationId);

/// One line: rules 2 and 3. Each its own lock, since a connection may be
/// long in the picking and a place is given meanwhile: rule 6.
#[derive(Default)]
struct Line {
    /// The turn of the request placed last, which the next one placed
    /// waits for.
    last: Mutex<Option<oneshot::Receiver<()>>>,
    /// The connection the line rides, and how many of its requests
    /// sent there are unanswered.
    riding: Mutex<Option<Riding>>,
}

/// Rule 3.
struct Riding {
    /// The connection, by its number in the pool.
    connection: u64,
    /// The line's requests sent on it and not yet answered.
    unanswered: usize,
}

impl Relays {
    /// Rule 1: the place of the message in `payload`, sent by `sender`, in
    /// the line of the first civilization its relay names; `None` for any
    /// other request, and for a message that carries no relay.
    pub async fn place(self: &Arc<Self>, payload: &[u8], sender: Commander) -> Option<Place> {
        let first = Addressee::peek(payload)?.relay?.0.into_iter().next()?;
        let key = (sender, first);
        let line = Arc::clone(self.lines.lock().await.entry(key).or_default());
        let (mine, next) = oneshot::channel();
        let before = line.last.lock().await.replace(next);
        Some(Place { relays: Arc::clone(self), key, line: Some(line), before, mine: Some(mine), sent_on: None })
    }

    /// Rule 7: a place of the line of `key` let go of it. Every clone of a
    /// line is made under the map's lock, so one found unshared here stays
    /// unshared.
    async fn release(&self, key: &Key) {
        let mut lines = self.lines.lock().await;
        if lines.get(key).is_some_and(|line| Arc::strong_count(line) == 1) {
            lines.remove(key);
        }
    }
}

/// One relayed message's place in its line, carried from the moment it
/// is read until it is answered or let go.
pub struct Place {
    /// Where its line is kept, and by what: rule 7.
    relays: Arc<Relays>,
    key: Key,
    /// Its line; taken at the drop, so that it is let go before the line
    /// is looked at.
    line: Option<Arc<Line>>,
    /// The turn before its own: rule 2.
    before: Option<oneshot::Receiver<()>>,
    /// Its own turn, given to the next once it is sent or let go.
    mine: Option<oneshot::Sender<()>>,
    /// The connection it was sent on, until it is answered: rule 3.
    sent_on: Option<u64>,
}

impl Place {
    /// Rule 2: wait until every request placed before this one in its
    /// line has been sent, or let go. Dropped midway, it still waits: see
    /// the drop.
    pub async fn turn(&mut self) {
        if let Some(before) = self.before.as_mut() {
            // Given or dropped, either is the turn.
            let _ = before.await;
        }
        self.before = None;
    }

    /// Rule 3, in its turn: the connection the line rides while it has
    /// a request unanswered there, else the one the pool gives for the
    /// record's civilization.
    pub async fn pick(&mut self, civilization: &Arc<Civilization>, record: &Record) -> Result<Picked, Fail> {
        let Some(line) = self.line.as_ref() else {
            return civilizations::pick(civilization, record).await;
        };
        let mut ridden = line.riding.lock().await;
        if let Some(riding) = ridden.as_mut().filter(|riding| riding.unanswered > 0) {
            if let Some(picked) = civilizations::pick_number(civilization, record, riding.connection).await {
                riding.unanswered += 1;
                self.sent_on = Some(riding.connection);
                return Ok(picked);
            }
        }
        let picked = civilizations::pick(civilization, record).await?;
        *ridden = Some(Riding { connection: picked.connection(), unanswered: 1 });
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
        if let (Some(line), Some(connection)) = (self.line.as_ref(), self.sent_on.take()) {
            unanswered(line, connection).await;
        }
    }
}

/// One fewer of the line's requests unanswered on `connection`, where
/// the line still rides it.
async fn unanswered(line: &Line, connection: u64) {
    if let Some(riding) = line.riding.lock().await.as_mut().filter(|riding| riding.connection == connection) {
        riding.unanswered = riding.unanswered.saturating_sub(1);
    }
}

/// A place let go — answered, refused, failed, or its task ended — gives
/// up its turn once its turn has come, and counts itself answered, where
/// it has not: rules 2 and 4; and its line goes with the last of its
/// places: rule 7. On a task of its own, since a drop cannot wait.
impl Drop for Place {
    fn drop(&mut self) {
        let (before, mine, sent_on) = (self.before.take(), self.mine.take(), self.sent_on.take());
        let Some(line) = self.line.take() else {
            return;
        };
        let (relays, key) = (Arc::clone(&self.relays), self.key);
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
            drop(line);
            relays.release(&key).await;
        });
    }
}
