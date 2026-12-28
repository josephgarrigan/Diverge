//! Saying which of an identity's connections are its own now.
//!
//! A provider serves one identity over any number of connections at
//! once, each by itself: nothing about a second connection of an
//! identity ends the first. So a client that lost every connection it
//! had — without the provider hearing of it, which is how a
//! connection is lost when a machine sleeps or a cable is pulled —
//! and connects again is served beside what it left behind: the
//! containers it ran, the paths it exposed, the listings it held, all
//! still held by connections nobody is at the other end of. A
//! generation is how the client says so. One question, one answer:
//! the client states a [`Generation`], the provider answers whether
//! it is taken, and the scope finishes.
//!
//! # The rules
//!
//! 1. **A connection is in no generation until it states one.** A
//!    connection that states none ends no other connection, and no
//!    statement of another's ends it.
//! 2. **A statement is held to the identity's other connections.**
//!    What it is compared with is the greatest generation any OTHER
//!    connection of the identity is in. The provider keeps nothing
//!    besides: where no other connection of the identity is in a
//!    generation there is nothing to compare with, and the statement
//!    is taken.
//! 3. **One that is not less is taken.** The connection is in the
//!    generation it stated from then on, and the answer is
//!    [`Current`](server::response::Frame::Current). A connection's
//!    generation is the last it stated that was taken.
//! 4. **A greater ends the lesser.** Every other connection of the
//!    identity that is in a lesser generation than one taken is
//!    ended: told so before the answer is sent, in no generation from
//!    then, and ended as a connection that was lost, everything open
//!    on it ending with it. The answer does not wait for that: for a
//!    moment after it, what a lesser generation held may be held
//!    still.
//! 5. **A lesser is stale.** A statement of less is answered
//!    [`Stale`](server::response::Frame::Stale), which carries the
//!    generation it was compared with; the finish follows, and the
//!    provider then ends the connection that stated it. The
//!    connection is in no generation from the statement on.
//! 6. **Judged where it is read, one at a time.** A statement is
//!    judged, and what it ends is told, before the provider reads the
//!    next request on its connection, whether or not the client
//!    waited for the answer. The statements of one identity are
//!    judged one after another: of two at once one is first, and the
//!    other is held to what the first left.
//! 7. **Nothing is taken from a connection that is ending.** A
//!    statement on a connection a greater generation ended, or on one
//!    answered stale, is not judged: its scope is finished with
//!    nothing before it.
//! 8. **Only an identity's own.** A statement reaches the connections
//!    of the identity that made it, and of no other.
//!
//! # What a client states
//!
//! Any number that is greater every time the client begins again
//! from no connection, and the same on every connection it makes
//! until then: a clock's reading at the moment it had none will do,
//! and so nothing has to be stored. A client answered
//! [`Stale`](server::response::Frame::Stale) knows the number to
//! exceed.
//!
//! A client states it before it opens anything that is kept on the
//! provider — a run, an exposure, a listing — so that nothing of its
//! is opened beside what a lesser generation left. Nothing holds it
//! to: rule 1 is what a connection that never states is under. An
//! [`info`](super::info), which keeps nothing, is asked before it or
//! after, as the client likes.
//!
//! [`Generation`] is the number. Split by who SENDS, as everywhere
//! else: a client states — so the statement is in [`client`] — and a
//! provider answers, so the answer is in [`server`].
//!
//! Its own file is flattened into it, so the number is named through
//! this module and not through the file it lives in.

#[allow(clippy::module_inception)]
mod generation;

pub use generation::*;

pub mod client;
pub mod server;
