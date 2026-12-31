//! A watched message: what the agent's log takes of it, sent as it
//! lands.

use diverge_sdk::civilization::agent_log::Item;
use diverge_sdk::civilization::endpoints::agents::message::server::response::Frame;
use diverge_sdk::civilization::endpoints::logs::Entry;
use tokio::sync::watch;

use crate::containers::message::{Admitted, Fate};
use crate::civilization::Civilization;
use crate::logs;
use super::sink::Sink;
use crate::serve::reply;
use crate::store::AgentId;

/// Answer a watched message, admitted as `admitted`, on `sink`: the
/// caller finishes what the sink answers on after. `latest` is the agent's log's
/// latest index, subscribed before the message was admitted, so that
/// the agent's deletion — the sender gone — ends the watch. The rules,
/// which are those of the
/// [response](diverge_sdk::civilization::endpoints::agents::message::server::response::Frame):
///
/// 1. **The fate first.** An error is the one answer; a fate never
///    said — the agent's pump died — is the civilization's error.
///    `Delivered` is not sent.
/// 2. **Then the echo.** The message's echo is waited for, as rule 4
///    of [`Message`](crate::containers::Message) states it: said, it
///    is the `logs_index` to send from; never said — the run's entry
///    for the message gone first — the one answer is `Dropped`.
/// 3. **Then the log, from the echo on**, each item as a logs read
///    gives it, read as far as the log goes and then again at each append,
///    up to and including the last:
///    - an `inactive`: the agent ceased working, the end of the run
///      the echo landed in;
///    - for a structured decision — the echo is one — the
///      `structured_decisions_response` whose `id` is the echo's: the
///      answer that carried its key, whatever was answered between;
///    - an `undeployed`, where no `inactive` came before it: the
///      run's end, kept as the last for a log that could not keep the
///      `inactive`.
/// 4. **A cancel ends it** wherever it waits — on the fate, on the
///    echo, on the next append — and so does the client's connection
///    going, and the agent's deletion. The message is not taken back.
/// 5. **A log that cannot be read** is the civilization's error, after the
///    items sent.
/// 5a. **The last deleted ends it**, unsent. A request may delete from
///    the log what a slow client was not sent yet: what is gone is
///    passed over, and where an `inactive` or an `undeployed` went with
///    it, the run the message landed in is over: see
///    [`last_ended`](crate::logs::last_ended).
/// 6. **An error counted again is sent again**, whole, under the same
///    `logs_index`, as a logs read that watches sends it — see
///    [`Again`](crate::logs::Again) — and is never the last.
/// Which item of a watched message's is its last: rule 3 of
/// [`watch`], kept apart so that whoever passes a watch's items on
/// knows the same end as whoever sends them.
#[derive(Debug, Default)]
pub struct Last {
    /// The decision's id, once its echo is read.
    decision: Option<u64>,
}

impl Last {
    /// Whether `item`, the next of the watch's, is its last.
    pub fn is(&mut self, item: &diverge_sdk::civilization::agent_log::ItemWrapper) -> bool {
        match &item.item {
            Item::UserStructuredDecisions(echoed) if self.decision.is_none() => {
                self.decision = Some(echoed.id);
                false
            }
            Item::StructuredDecisionsResponse(response) => self.decision == Some(response.id),
            Item::Inactive(_) | Item::Undeployed(_) => true,
            _ => false,
        }
    }
}

pub async fn watch(sink: &Sink<'_>, civilization: &Civilization, id: AgentId, admitted: Admitted, mut latest: watch::Receiver<u64>) {
    // Rule 1.
    let fate = tokio::select! {
        fate = admitted.fate => fate,
        () = sink.cancelled() => return,
    };
    match fate {
        Ok(Fate::Delivered) => {}
        Ok(Fate::Error(error)) => return sink.send(&Frame::Error(error)).await,
        Err(_) => {
            return sink.send(&Frame::Error(reply::failure(&"the message's delivery ended before its fate was known"))).await;
        }
    }
    // Rule 2.
    let echo = tokio::select! {
        echo = admitted.echo => echo,
        () = sink.cancelled() => return,
    };
    let Ok(mut next) = echo else {
        return sink.send(&Frame::Dropped).await;
    };
    // Rule 3.
    let mut last = Last::default();
    // Rule 6.
    let mut again = logs::Again::new();
    let every = logs::Filter::default();
    loop {
        let page = match logs::page(&civilization.store, id, again.index(), next, u64::MAX, &every).await {
            Ok(page) => page,
            Err(error) => return sink.send(&Frame::Error(reply::failure(&error))).await,
        };
        // Rule 6.
        if let Some(counted) = again.read(page.again, page.length) {
            sink.send(&Frame::Item(Entry::Agent(counted))).await;
        }
        // The number the next item has, unless it was deleted.
        let mut expected = next;
        for item in page.items {
            if item.logs_index > expected && passed(civilization, id, expected).await {
                return;
            }
            expected = item.logs_index + 1;
            let ended = last.is(&item);
            again.sent(&item, page.length);
            sink.send(&Frame::Item(Entry::Agent(item))).await;
            if ended {
                return;
            }
        }
        next = page.next;
        if page.more {
            continue;
        }
        if next > expected && passed(civilization, id, expected).await {
            return;
        }
        // Rule 4.
        tokio::select! {
            changed = latest.changed() => {
                if changed.is_err() {
                    return;
                }
            }
            () = sink.cancelled() => return,
        }
    }
}


/// Rule 5a: whether an end of a stretch numbered `from` or later was
/// deleted. A record that cannot be read is taken to say so: a watch
/// that ended early is asked again, and one that missed its end would
/// wait for good.
async fn passed(civilization: &Civilization, id: AgentId, from: u64) -> bool {
    logs::last_ended(&civilization.store, id).await.map_or(true, |ended| ended >= from)
}
