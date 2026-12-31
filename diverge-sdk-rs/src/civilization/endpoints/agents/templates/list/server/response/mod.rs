//! The list response: a template added, changed or removed, the
//! word that the list is whole, unauthorized, or a failure.
//!
//! [`Frame`] is what a response frame holds — one [`Listed`] as it
//! comes to be listed, changes, or goes, the word, unauthorized, or a
//! failure. [`Listed`] is what one template is: one template as
//! the civilization holds it — its id, when it was made, who made it — its
//! [`creator`](crate::civilization::creator) — its tags, and the template
//! itself.

mod frame;
mod listed;

pub use frame::*;
pub use listed::*;
