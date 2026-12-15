//! What a server's response frame carries for a tool's memory usage.

/// The answer: the one every usage has. See
/// [`usage::Frame`](crate::daemon::usage::Frame).
pub type Frame = crate::daemon::usage::Frame;

/// That frame, not read: see
/// [`usage::FrameError`](crate::daemon::usage::FrameError).
pub type FrameError = crate::daemon::usage::FrameError;
