//! The frame-level server: the half that is told about scopes and
//! answers inside them.
//!
//! What a provider holds for every connection a caller makes, and
//! what the proxy inside a container holds for the provider's
//! connection into it. It takes a
//! [`Connection`](crate::wire::connection::Connection) — incoming or
//! outgoing, because a provider usually waits to be connected to and
//! sometimes connects to a caller it cannot otherwise reach, and
//! answers the same frames either way — and yields the scopes the far
//! end opens, each with the bytes that opened it and nothing decoded:
//! which request vocabulary those bytes are in is the
//! `provider`'s or the proxy's to
//! know, not this half's.
//!
//! # The socket, and only the socket
//!
//! What this half cannot do is make one. The crate brings `axum`
//! without `http1` or `http2`, and `tokio-tungstenite` with `stream`
//! and `connect` — enough to name both socket types, and to dial the
//! one place this crate dials, not to serve. A provider stands up its
//! own server, or connects with its own client, and hands over what
//! comes out. Which keeps the choice where it belongs: where the
//! endpoint lives, what the URL is, what authenticates the upgrade,
//! what else that server or process does — none of it is a
//! protocol's business.
//!
//! # Nothing is re-exported
//!
//! A provider that hands over a socket already depends on axum, and
//! naming `axum::extract::ws::WebSocket` through this crate would put
//! a second path on somebody else's type — one that says nothing new
//! and goes stale the day the version underneath it moves. What
//! [`connection`](crate::wire::connection) takes, it takes by that
//! name. The [`frame`](crate::wire::frame) layer stays free of both
//! libraries regardless: it decodes `&[u8]`.
//!
//! # What is here
//!
//! Two types that do something, and the whole shape is in how they
//! divide.
//!
//! [`session`] is a connection: it takes one, splits it, and answers
//! with the scopes a client opens on it, as [`received`] things. A
//! [`scope_handle`] is one of those scopes: what was asked, the
//! channels the client opens inside it, and the channels this end
//! opens back.
//!
//! The reading is all in the first and the writing is all in the
//! second. So a [`Session`](session::Session) holds the read half and
//! shares the write half out, and a
//! [`ScopeHandle`](scope_handle::ScopeHandle) carries a share of it
//! along with its own inbox.
//!
//! [`channel`] is what a scope gets back when it opens one — a number
//! and the receiver its answers arrive on. Data and nothing else, which
//! is why it sits beside the handle rather than inside it: what makes
//! one is the handle's business, and what to do with one is a caller's.
//!
//! `notice` is the queue running the other way, from the scopes back to
//! the session, carrying the two things a session cannot work out for
//! itself: where a channel's answer should land, and what has ended. It
//! is private, because a session makes both ends of it and there is
//! nothing for a caller to wire up.
//!
//! # Why it is not the caller half turned around
//!
//! [`client`](crate::wire::client) is a router and a handle, and
//! neither shape survives the crossing. The reason is the one
//! asymmetry in the whole wire: **a client mints scope numbers and a
//! server only ever learns them.**
//!
//! A client arranges where a scope's frames will go before it opens
//! one, so something must hold those arrangements and match arriving
//! frames against them. That is routing, and it is a job worth a type.
//! Nothing here can arrange a SCOPE — a server is told about those —
//! so what would have been a router is a loop that reads frames and
//! hands out the ones that open something, which is what a
//! [`Session`](session::Session) is.
//!
//! Channels are the other way round: a channel this end opens is this
//! end's to number, and its answer needs somewhere to land before it
//! arrives. So a session routes for the half it opens and merely
//! delivers for the half it is told about, and the one queue running
//! back to it is what carries the difference.
//!
//! The handle divides the other way for the same reason. A client's is
//! a shared, cloneable writer that hands out scopes it CREATED, and
//! every clone can create another. A server creates none, so there is
//! nothing to share at that level: the writing belongs to the
//! individual scope, and that is where the connection's write half
//! ends up. Sharing happens one level down instead: a
//! [`ScopeHandle`](scope_handle::ScopeHandle) takes `&self`
//! throughout, so several tasks can answer one scope at once. A
//! client shares the thing that makes scopes; a server shares the
//! scope.
//!
//! # Rules 3 to 7 of a cancel, at this end
//!
//! The rules are [`cancel`](crate::wire::cancel)'s; what each is here:
//!
//! 3. **No room.** A [`Session`](session::Session) asks of every
//!    channel request whether it is one of its scope's cancels before
//!    it counts room for it: a cancel is never filed in the scope's
//!    inbox, so it cannot be the frame that arrives without room, and
//!    it does not wait behind the channel requests a handler has not
//!    read.
//! 4. **Acted on where it arrives.** A session is made with its
//!    protocol's table of cancels
//!    ([`Session::new`](session::Session::new)), and reads a scope's
//!    cancels off the request that opens it — so they are known before
//!    the scope's first channel request can arrive, and none is lost
//!    to a handler that has not started. On a scope's cancel the
//!    session ends every window under the scope, closes its inbox and
//!    sends the cancel's own finish and the scope's; on a channel's,
//!    it ends that channel's window and sends that channel's finish
//!    and the cancel's own. A handler learns of it from
//!    [`ScopeHandle::over`](scope_handle::ScopeHandle::over) and
//!    [`ScopeHandle::cancelled`](scope_handle::ScopeHandle::cancelled),
//!    and every send it makes on what was cancelled returns at once and
//!    sends nothing.
//! 5. **Nothing for what is over.** A cancel for a scope the session
//!    no longer holds is dropped; one for a scope whose handle has
//!    finished, or for a channel already answered or never opened, is
//!    answered with its own finish and changes nothing. A scope, and a
//!    channel, is finished exactly once: by its handler or by the
//!    cancel, whichever ends it first.
//! 6. **Sent on letting go.** Not from this end.
//! 7. **One way.** A server sends no cancel: a
//!    [`Channel`](channel::Channel) it opened and lets go of says
//!    nothing to its client, and what the client still answers on it
//!    is discarded where it lands.
//!
//! # The handshake is in front
//!
//! A connection reaches a [`session`] only once its
//! [`handshake`](crate::wire::handshake) is done — this end the
//! connector or the connectee, whichever it is — so a session never
//! judges a token. A token that arrives after it is
//! [`Received::Auth`](received::Received::Auth), a violation the
//! holder ends the connection on.

pub mod answer;
pub mod answers;
pub mod channel;
mod notice;
pub mod received;
pub mod scope_handle;
pub mod session;
