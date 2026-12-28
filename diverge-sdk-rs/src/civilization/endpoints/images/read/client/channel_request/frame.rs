//! What a client's channel request frame carries on the civilization's oci
//! scope.

/// The provider's oci channel requests, the same tags and the same
/// bodies: `0` a manifest, `1` a blob, `2` the proof, `3` the cancel,
/// `4` the image's DIVERGE.md, `5` to `7` its icons, and `8`, which
/// only a civilization acts on, to look no further.
/// See [`images::read::client::channel_request::Frame`](crate::provider::endpoints::images::read::client::channel_request::Frame).
///
/// An alias rather than a re-export because this module is real: the
/// path says this scope's channel requests live here, and they do,
/// rather than naming somewhere else and hoping a reader follows. What
/// the alias points at is right there in the signature.
pub type Frame = crate::provider::endpoints::images::read::client::channel_request::Frame;

/// A channel request that could not be read: the provider scope's own.
pub type FrameError = crate::provider::endpoints::images::read::client::channel_request::FrameError;

/// What the request says of cancels: the provider's, as the frame is.
pub const CANCELS: crate::wire::cancel::Cancels = crate::provider::endpoints::images::read::client::channel_request::CANCELS;
