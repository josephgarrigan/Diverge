//! The get response: the civilization, no such civilization, unauthorized, or a
//! failure. The civilization comes back as
//! [`Civilization`](crate::civilization::endpoints::civilizations::list::server::response::Civilization),
//! the very shape a list reports it in, defined beside the list and not
//! repeated here.

mod frame;

pub use frame::*;
