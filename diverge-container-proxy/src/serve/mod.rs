//! The scopes the server opens past the begin, each served to its
//! end: one tree watched, one file read, one file
//! written, one request through the program's
//! frontend or its API.

mod api;
mod door;
mod exec;
mod frontend;
mod read;
mod terminal;
mod tree;
mod write;

pub use api::*;
pub use exec::*;
pub use frontend::*;
pub use read::*;
pub use terminal::*;
pub use tree::*;
pub use write::*;
