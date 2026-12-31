//! The list response: an event added or changed, the word that the
//! list is whole, unauthorized, or a failure.
//!
//! [`Frame`] is what a response frame holds — one
//! [`Event`](crate::civilization::endpoints::events::Event) as it comes to
//! be listed or its count changes, the word, unauthorized, or a failure.
//! What one event is, is the family's: see
//! [`events`](crate::civilization::endpoints::events).

mod frame;

pub use frame::*;
