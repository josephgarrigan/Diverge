//! The list response: the civilizations, one value each, or a failure.
//!
//! [`Frame`] is what a response frame holds — one [`Civilization`],
//! unauthorized, or a failure. [`Civilization`] is what one is.

mod frame;

pub use frame::*;
pub use crate::civilization::endpoints::civilizations::Civilization;
