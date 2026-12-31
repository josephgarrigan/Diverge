//! The eight requests over accounts, served.
//!
//! One handler per request, each the shape [`serve`](super) states.
//! A create and an edit name an authorizer, held to what one is by
//! [`authorizers`](crate::authorizers).

mod closing;
pub mod create;
pub mod delete;
pub mod disconnect;
pub mod edit;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;
