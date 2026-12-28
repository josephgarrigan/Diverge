//! Over images: the civilization's Stores, by the tags of their providers.
//!
//! An image is no record of the civilization's: a request names one by its
//! digest. What the civilization does hold is a Store on each provider that
//! keeps one, and that is what a grant over images reaches: an object
//! of the [`Action`]s held and how far they reach,
//! `{"images":{"actions":["push","list"],"within":"any"}}`. Here
//! `within` is `"any"`, the providers [`Listed`] by identity, or the
//! shared [`Tags`](crate::shared::permission::Tags) test over the
//! providers' records' tags, as it is for
//! [`providers`](crate::shared::permission::providers);
//! the civilization's own grant may also name providers by identity: see
//! [`civilization::grant::images`](crate::civilization::grant::images), which
//! states how each action is judged.
//!
//! [`Permission`] is that object as a type.

mod action;
mod listed;
mod permission;

pub use action::*;
pub use listed::*;
pub use permission::*;
