//! Stating a generation.

use std::fmt;

use super::super::super::Generation;
use super::super::super::server::response;
use super::super::request;
use crate::wire::client::handle::{Handle, SendError};
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::wire::frame;

/// State the generation the connection of `handle` is in, and wait
/// for the provider to take it: `Ok` is the provider's
/// [`Current`](response::Frame::Current).
///
/// # A stale one is an error
///
/// [`ExecuteError::Stale`] is the provider's
/// [`Stale`](response::Frame::Stale): another connection of the
/// identity is in a greater generation, which the error carries, and
/// the provider ends this connection. A caller that still means to be
/// served states a greater one on its next.
///
/// # It reads one frame and leaves
///
/// As [`info`](crate::provider::endpoints::info::client::execute::execute)
/// does: one request, one answer, no channel, and the finish that
/// follows the answer is never read. There is no timeout: a provider
/// that never answers is waited on until the connection ends, which
/// is [`ExecuteError::Closed`].
pub async fn execute(handle: &Handle, request: &request::Frame) -> Result<(), ExecuteError> {
    let mut payload = Vec::new();
    request.encode(&mut Writer::new(&mut payload)).map_err(ExecuteError::Encode)?;
    let mut scope = handle.send_request(&payload).await.map_err(ExecuteError::Send)?;
    let bytes = scope.response_receiver.recv().await.ok_or(ExecuteError::Closed)?;
    let envelope = frame::server::ServerFrame::decode(&bytes).map_err(ExecuteError::Frame)?;
    // A router puts only a response and its finish on a scope's
    // response stream, so the only other thing this can be is a finish
    // arriving first — a scope that ended without saying anything,
    // which is what a provider that does not know the request does.
    let frame::server::ServerFrame::Response { payload, .. } = envelope else {
        return Err(ExecuteError::Unanswered);
    };
    match response::Frame::decode(payload).map_err(ExecuteError::Response)? {
        response::Frame::Current => Ok(()),
        response::Frame::Stale(stale) => Err(ExecuteError::Stale(stale.generation)),
    }
}

/// A generation that was not taken.
#[derive(Debug)]
pub enum ExecuteError {
    /// The request did not serialize.
    Encode(serde_json::Error),
    /// The request never went out.
    Send(SendError),
    /// The connection ended before an answer arrived.
    Closed,
    /// The provider finished the scope without answering: it does not
    /// know the request, or the connection is one it is ending.
    Unanswered,
    /// What came back was not a frame.
    Frame(frame::FrameError),
    /// The answer did not parse.
    Response(response::FrameError),
    /// The generation stated is less than that of another connection
    /// of the identity, which this is. The provider ends the
    /// connection.
    Stale(Generation),
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecuteError::Encode(error) => write!(f, "the generation did not serialize: {error}"),
            ExecuteError::Send(error) => write!(f, "the request never went out: {error}"),
            ExecuteError::Closed => f.write_str("the connection ended before the generation was answered"),
            ExecuteError::Unanswered => f.write_str("the scope finished without an answer to the generation"),
            ExecuteError::Frame(error) => write!(f, "generation answer did not decode: {error}"),
            ExecuteError::Response(error) => write!(f, "generation answer did not parse: {error}"),
            ExecuteError::Stale(generation) => write!(f, "the generation is stale: the provider serves generation {generation} of this identity"),
        }
    }
}

impl std::error::Error for ExecuteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ExecuteError::Encode(error) => Some(error),
            ExecuteError::Send(error) => Some(error),
            ExecuteError::Frame(error) => Some(error),
            ExecuteError::Response(error) => Some(error),
            ExecuteError::Closed | ExecuteError::Unanswered | ExecuteError::Stale(_) => None,
        }
    }
}
