//! What a client's channel response frame carries on an upload's
//! content channel.

/// A piece of the file, or a failure: see
/// [`upload::Frame`](crate::shared::containers::upload::Frame).
///
/// An alias rather than a re-export: the
/// path says this scope's answer lives here, and it does.
pub type Frame<'a> = crate::shared::containers::upload::Frame<'a>;
