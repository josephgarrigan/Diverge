//! `agy` CLI installation, stdin queueing, subprocess launch, and stream reading.

mod echoes;
mod enqueue;
pub mod error;
mod install;
mod session_id;
mod spawn;
mod stdin;
mod writer;

pub use enqueue::{Closed, enqueue};
pub use install::installed;
pub use session_id::{remember, session_id};
pub use spawn::spawn;
pub use stdin::blocks;
