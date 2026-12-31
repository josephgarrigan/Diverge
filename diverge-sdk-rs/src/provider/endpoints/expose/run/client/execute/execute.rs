//! Opening an exposure.

use std::fmt;

use super::super::super::server::response;
use super::super::request;
use super::Exposing;
use crate::shared::error::Error;
use crate::wire::client::handle::{Handle, SendError};
use crate::wire::decode::Decode as _;
use crate::wire::encode::{Encode, Writer};
use crate::wire::frame;

/// Expose `request`'s path through the provider.
///
/// The request goes out, and the scope's first frame decides:
/// `Exposed`, one of the three refusals, or a finish with nothing
/// before it. On `Exposed` what comes back is the [`Exposing`]: the
/// scope, held. Every request the provider forwards is yielded by
/// [`Exposing::next`], to be answered here.
pub async fn execute(handle: &Handle, request: &request::Frame) -> Result<Exposing, ExecuteError> {
    let mut payload = Vec::new();
    request.encode(&mut Writer::new(&mut payload)).map_err(ExecuteError::Request)?;
    let mut scope = handle.send_request(&payload).await.map_err(ExecuteError::Send)?;
    let bytes = scope.response_receiver.recv().await.ok_or(ExecuteError::Closed)?;
    let envelope = frame::server::ServerFrame::decode(&bytes).map_err(ExecuteError::Frame)?;
    let payload = match envelope {
        frame::server::ServerFrame::Response { payload, .. } => payload,
        frame::server::ServerFrame::ResponseFinish { .. } => return Err(ExecuteError::Unanswered),
        _ => return Err(ExecuteError::Misrouted),
    };
    match response::Frame::decode(payload).map_err(ExecuteError::Response)? {
        response::Frame::Exposed => {}
        response::Frame::Error(error) => return Err(ExecuteError::Provider(error)),
        response::Frame::Unsupported => return Err(ExecuteError::Unsupported),
        response::Frame::AlreadyExposed => return Err(ExecuteError::AlreadyExposed),
    }
    Ok(Exposing::new(handle.clone(), scope.scope, scope.response_receiver, scope.request_receiver))
}

/// An exposure that never opened.
#[derive(Debug)]
pub enum ExecuteError {
    /// The request did not serialize.
    Request(serde_json::Error),
    /// The request never went out.
    Send(SendError),
    /// The connection ended before anything came back.
    Closed,
    /// What came back was not a frame.
    Frame(frame::FrameError),
    /// The scope finished without an answer in it.
    Unanswered,
    /// A frame arrived that does not belong on the main stream.
    Misrouted,
    /// The response frame did not parse.
    Response(response::FrameError),
    /// The provider refused in its own words: `{"kind":"invalid"}`.
    Provider(Error),
    /// The provider refused: it does not expose. The protocol's
    /// defined refusal, not a failure.
    Unsupported,
    /// The provider refused: this identity exposes the path already.
    /// The protocol's defined refusal, not a failure.
    AlreadyExposed,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecuteError::Request(error) => write!(f, "expose run request did not serialize: {error}"),
            ExecuteError::Send(error) => write!(f, "the request never went out: {error}"),
            ExecuteError::Closed => f.write_str("connection ended before the expose run answered"),
            ExecuteError::Frame(error) => write!(f, "expose run answer did not decode: {error}"),
            ExecuteError::Unanswered => f.write_str("the expose run finished without an answer"),
            ExecuteError::Misrouted => f.write_str("a frame arrived that does not belong on the main stream"),
            ExecuteError::Response(error) => write!(f, "expose run answer did not parse: {error}"),
            ExecuteError::Provider(error) => write!(f, "the provider refused the exposure: {error}"),
            ExecuteError::Unsupported => f.write_str("the provider does not expose"),
            ExecuteError::AlreadyExposed => f.write_str("the path is exposed already"),
        }
    }
}

impl std::error::Error for ExecuteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ExecuteError::Request(error) => Some(error),
            ExecuteError::Send(error) => Some(error),
            ExecuteError::Frame(error) => Some(error),
            ExecuteError::Response(error) => Some(error),
            ExecuteError::Closed
            | ExecuteError::Unanswered
            | ExecuteError::Misrouted
            | ExecuteError::Provider(_)
            | ExecuteError::Unsupported
            | ExecuteError::AlreadyExposed => None,
        }
    }
}
