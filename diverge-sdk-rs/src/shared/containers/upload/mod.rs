//! The content of one file on its way in, as a client answers a
//! content channel with it: a body piece of at most
//! [`CHUNK_SIZE`](crate::CHUNK_SIZE), appended to the pieces before it,
//! or an error that abandons that file. A file of zero bytes is one
//! empty piece. The channel's finish is the end of the file. See
//! [`Frame`].

mod frame;

pub use frame::*;
