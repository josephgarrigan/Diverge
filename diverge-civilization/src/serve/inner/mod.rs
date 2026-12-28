//! What the edits share: a record's editable members, patched.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod patched;

pub use patched::*;
