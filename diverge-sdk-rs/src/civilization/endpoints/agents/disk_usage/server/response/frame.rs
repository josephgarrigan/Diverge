//! What a server's response frame carries for an agent's disk usage.

/// The answer: the one every usage has. See
/// [`usage::Frame`](crate::civilization::usage::Frame).
pub type Frame = crate::civilization::usage::Frame;

/// That frame, not read: see
/// [`usage::FrameError`](crate::civilization::usage::FrameError).
pub type FrameError = crate::civilization::usage::FrameError;
