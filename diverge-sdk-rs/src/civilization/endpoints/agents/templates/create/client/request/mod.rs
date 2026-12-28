//! Create request data.
//!
//! What a caller hands the civilization to make a template: the
//! [`Template`](crate::civilization::endpoints::agents::templates::Template) itself, and nothing else — no
//! name, since the template's id is its hash.

mod frame;

pub use frame::*;
