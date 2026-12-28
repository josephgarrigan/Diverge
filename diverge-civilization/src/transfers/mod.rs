//! A file or a directory copied out of a source into a destination,
//! on the civilization's own connections: the bytes never reach the client.
//!
//! A [`Source`] is an opened container; what is at its
//! path is a file, landing at the destination path replaced whole, or
//! a directory, landing file by file at the destination joined with
//! each file's path within it, nothing removed. A destination is a
//! path in an agent's or a tool's container — started or joined for
//! the operation. Two containers on
//! one provider copy through the provider, the bytes staying there;
//! every other pair streams through the civilization. [`copy`] is the whole
//! of it, and [`Fail`] why it did not land.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod copy;
mod fail;
mod sink;
mod source;

pub use copy::*;
pub use fail::*;
pub use sink::*;
pub use source::*;
