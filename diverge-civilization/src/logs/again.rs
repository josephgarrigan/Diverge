//! An entry a watch sent that may be counted again.

use super::Entry;

/// The entry a watch sent last, kept while its error may still be
/// counted — see [Repeats](diverge_sdk::civilization::agent_log::Error#repeats)
/// — so that the watch sends it again each time it is. The rules:
///
/// 1. **Kept only while it may change**: an entry that holds an error
///    and was the log's latest when it was read. Anything sent after it
///    takes its place, kept or not.
/// 2. **Read again at every wake**, with the log's length and before
///    the items after it, in one statement: see
///    [`page`](super::page).
/// 3. **Sent again where it changed** — counted since it was sent —
///    and kept as it now is.
/// 4. **Let go once anything follows it**: an entry with an entry
///    after it, read in the same statement as the length, can be counted
///    no more, and what was read of it is final.
#[derive(Debug)]
pub struct Again<E> {
    sent: Option<E>,
}

impl<E: Entry> Default for Again<E> {
    fn default() -> Self {
        Again { sent: None }
    }
}

impl<E: Entry> Again<E> {
    /// Nothing sent yet.
    pub fn new() -> Self {
        Again::default()
    }

    /// Rule 2: the `logs_index` to read again, where one is kept.
    pub fn index(&self) -> Option<u64> {
        self.sent.as_ref().map(Entry::logs_index)
    }

    /// Rules 3 and 4: the entry kept, `fresh` as read again from a log
    /// `length` long. The entry to send again, where it changed.
    pub fn read(&mut self, fresh: Option<E>, length: u64) -> Option<E> {
        let sent = self.sent.take()?;
        let fresh = fresh?;
        let changed = fresh != sent;
        if fresh.logs_index() == length {
            self.sent = Some(fresh.clone());
        }
        changed.then_some(fresh)
    }

    /// Rule 1: `entry`, just sent, read from a log `length` long.
    pub fn sent(&mut self, entry: &E, length: u64) {
        self.sent = (entry.error().is_some() && entry.logs_index() == length).then(|| entry.clone());
    }
}
