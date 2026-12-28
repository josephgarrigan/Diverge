//! Cancels: how what is running in a scope is stopped.
//!
//! A cancel is no frame type of its own. It is a channel request, of
//! the request it is sent in: each request says which of its channel
//! requests cancel, and what. This module is how the wire is told, so
//! that a cancel is acted on where it arrives and sent where a reader
//! is let go of, by one piece of logic for every request.
//!
//! The rules:
//!
//! 1. **A cancel is explicit, and belongs to what it stops.** A request
//!    defines its own cancel, which ends its scope; a channel that can
//!    be stopped has a cancel of its own in the scope it lives in,
//!    which names it by its number. A channel with no cancel is not
//!    stopped apart from its scope. Nothing but a cancel, a finish or
//!    the connection's end stops a sender: a reader that reads no more
//!    says nothing, and its stream stays open.
//! 2. **Two forms.** A scope's cancel is one byte, its tag
//!    ([`Cancels::scope`]). A channel's cancel is five: its tag, then
//!    the number of the channel it stops as its opener chose it, a
//!    `u32`, big-endian ([`Cancels::channels`]). Each is answered by a
//!    bare channel response finish.
//! 3. **No room.** A cancel needs no room and never waits, as a finish
//!    does not: it is not counted against the scope's channel requests,
//!    and not filed in the queue they are read from.
//! 4. **Acted on where it arrives.** The end that reads the connection
//!    recognizes it ([`Cancels::recognize`]) and ends what it stops
//!    then, whatever the request's handler is doing: every window under
//!    a cancelled scope ends, or the one window of a cancelled channel,
//!    so a send that waits returns and a later one sends nothing; and
//!    the finish of what was cancelled is sent, and nothing else on it.
//! 5. **Nothing for what is over.** A cancel that names a scope or a
//!    channel that has ended, or that never was, is nothing.
//! 6. **Sent on letting go.** A reader of a scope's answer, or of a
//!    channel's, that is let go of before the finish sends the cancel
//!    of what it read, where there is one — see
//!    [`Receiver::arm`](super::credit::Receiver::arm). A request that
//!    answers once has none: nothing is left to stop.
//! 7. **One way.** A client cancels what it asked for. No server sends
//!    its client a cancel of the wire's: where a server has no use for
//!    more of what its client streams to it, it goes on taking it, and
//!    the client stops at the outcome it is given. An endpoint whose
//!    server needs to stop an answer its client streams defines a
//!    request of its own for it, which is an ordinary channel request:
//!    it needs room, it is read by whoever serves the scope's asks,
//!    and none of these rules is about it.

use bytes::Bytes;

/// How a request's scope is cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeCancel {
    /// It is not: the request answers once, or ends by other means.
    None,
    /// By the channel request whose payload leads with this tag.
    Tag(u8),
    /// By any channel request at all: the request defines no other, so
    /// its payload is nothing.
    Any,
}

/// What a request says of cancels: how its scope is cancelled, and the
/// tags of the channel requests that cancel one of its channels, each
/// beside the tag of the channel request that opens the channels it
/// cancels.
///
/// Read off the first byte of a request's payload by its protocol's
/// own table — see [`Protocol`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancels {
    /// The scope's own cancel.
    pub scope: ScopeCancel,
    /// Each channel a client may stop apart from its scope: the tag of
    /// the channel request that opens one, then the tag of the one that
    /// cancels it.
    pub channels: &'static [(u8, u8)],
}

/// What a cancel stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cancelled {
    /// The scope it was sent in.
    Scope,
    /// The channel of this number, in the numbering of the end that
    /// opened it, which is the end that sent the cancel.
    Channel(u32),
}

impl Cancels {
    /// A request nothing of which is cancelled.
    pub const NONE: Cancels = Cancels { scope: ScopeCancel::None, channels: &[] };

    /// A request whose scope is cancelled by the channel request of tag
    /// `tag`, and none of whose channels is cancelled apart from it.
    pub const fn scope(tag: u8) -> Cancels {
        Cancels { scope: ScopeCancel::Tag(tag), channels: &[] }
    }

    /// A request whose scope is cancelled by any channel request.
    pub const fn any() -> Cancels {
        Cancels { scope: ScopeCancel::Any, channels: &[] }
    }

    /// The same, with these channels each cancelled by a channel
    /// request of its own: `(opens, cancels)` tags.
    pub const fn with_channels(self, channels: &'static [(u8, u8)]) -> Cancels {
        Cancels { scope: self.scope, channels }
    }

    /// Rule 4: whether a channel request's payload is one of this
    /// request's cancels, and what it stops.
    ///
    /// The rules:
    ///
    /// 1. Under [`ScopeCancel::Any`], every payload is the scope's
    ///    cancel.
    /// 2. A payload that leads with the scope's cancel tag is the
    ///    scope's cancel, whatever follows the tag.
    /// 3. A payload that leads with a channel's cancel tag and carries
    ///    the four bytes of a number after it cancels the channel of
    ///    that number.
    /// 4. Anything else is no cancel.
    pub fn recognize(&self, payload: &[u8]) -> Option<Cancelled> {
        match (self.scope, payload.first()) {
            (ScopeCancel::Any, _) => return Some(Cancelled::Scope),
            (ScopeCancel::Tag(tag), Some(first)) if tag == *first => return Some(Cancelled::Scope),
            _ => {}
        }
        let first = payload.first()?;
        if !self.channels.iter().any(|(_, cancel)| cancel == first) {
            return None;
        }
        channel_of(payload).map(Cancelled::Channel)
    }

    /// The payload that cancels the scope, where the request has one.
    pub fn of_scope(&self) -> Option<Bytes> {
        match self.scope {
            ScopeCancel::None => None,
            ScopeCancel::Tag(tag) => Some(Bytes::copy_from_slice(&[tag])),
            ScopeCancel::Any => Some(Bytes::new()),
        }
    }

    /// The payload that cancels the channel `channel`, which the channel
    /// request `opening` opened, where such a channel has a cancel.
    pub fn of_channel(&self, opening: &[u8], channel: u32) -> Option<Bytes> {
        let tag = opening.first()?;
        let (_, cancel) = self.channels.iter().find(|(opens, _)| opens == tag)?;
        Some(channel_cancel(*cancel, channel))
    }
}

/// A channel's cancel as its payload: `tag`, then the channel's number.
pub fn channel_cancel(tag: u8, channel: u32) -> Bytes {
    let mut payload = Vec::with_capacity(5);
    payload.push(tag);
    payload.extend_from_slice(&channel.to_be_bytes());
    Bytes::from(payload)
}

/// The number a channel cancel carries after its tag; `None` for a
/// payload too short to hold one.
pub fn channel_of(payload: &[u8]) -> Option<u32> {
    match payload {
        [_, a, b, c, d, ..] => Some(u32::from_be_bytes([*a, *b, *c, *d])),
        _ => None,
    }
}

/// One protocol's table: what the request with this payload says of
/// cancels. Each of the three request enums has one —
/// [`civilization`](crate::civilization::endpoints::cancels),
/// [`provider`](crate::provider::endpoints::cancels) and
/// [`container proxy`](crate::container_proxy::outside::endpoints::cancels)
/// — and a connection is opened with its protocol's, at either end.
pub type Protocol = fn(&[u8]) -> Cancels;

/// The table of a connection no request of which is cancelled.
pub fn none(_: &[u8]) -> Cancels {
    Cancels::NONE
}
