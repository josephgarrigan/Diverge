//! Whom a message request is for, read without the rest of it.

use serde::Deserialize;

use super::TAG;
use crate::civilization::reference;
use crate::shared::relay::Relay;

/// The two members of a message request that say whom it is for and
/// where it is served, read off the request's payload with everything
/// else in it skipped. What a civilization reads as a request arrives, to
/// give the message its place in the order it came in — see
/// [the order](crate::civilization::endpoints::agents::message#the-order) —
/// before anything is made of its content, which may be large. The
/// rules:
///
/// 1. **The same members, read the same way** as the
///    [`Frame`](super::Frame) reads them, so a payload this does not
///    read is one the frame does not read either.
/// 2. **Nothing else is kept.** The message, its content and `watch`
///    are passed over, not parsed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Addressee {
    /// The agent, as the request names it.
    pub agent: reference::Agent,

    /// The civilizations the request is relayed along, when it names any.
    #[serde(default)]
    pub relay: Option<Relay>,
}

impl Addressee {
    /// Whom the message request in `payload` is for: `None` for a
    /// payload that is no message request, or that does not read.
    pub fn peek(payload: &[u8]) -> Option<Addressee> {
        let (tag, rest) = payload.split_first()?;
        if *tag != TAG {
            return None;
        }
        serde_json::from_slice(rest).ok()
    }
}
