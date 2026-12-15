//! What a provider sends back on a tool container run: the id, or a
//! failure. See [`Frame`].

mod frame;
mod id;

pub use frame::*;
pub use id::*;
