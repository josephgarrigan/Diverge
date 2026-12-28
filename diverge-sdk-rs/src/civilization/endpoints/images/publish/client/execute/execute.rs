//! Opening the scope.

use super::super::request;
use super::super::super::server::response;
use crate::civilization::client::stream;
use crate::wire::client::handle::Handle;
use crate::wire::decode::Decode as _;
use crate::wire::encode::{Encode as _, Writer};

/// An images publish that did not open.
pub type OpenError = stream::OpenError<serde_json::Error>;

/// The stream of a publish: one [`response::Frame`] per response,
/// ended by the civilization's finish.
pub type ExecuteStream = stream::ExecuteStream<response::Frame, response::FrameError>;

/// Ask the civilization to publish, and hand back the stream of what it
/// answers, without reading anything: what happened as it happened,
/// then the one answer that ends it — see [`response::Frame`] — then
/// the civilization's finish. The civilization opens no channel on the scope. The
/// stream dropped before that finish sends the request's
/// [`Cancel`](super::super::channel_request::Frame::Cancel) by itself,
/// and the civilization stops where it arrives (see
/// [`cancel`](crate::wire::cancel)).
pub async fn execute(handle: &Handle, request: &request::Frame) -> Result<ExecuteStream, OpenError> {
    let mut payload = Vec::new();
    request.encode(&mut Writer::new(&mut payload)).map_err(stream::OpenError::Request)?;
    let scope = handle.send_request(&payload).await.map_err(stream::OpenError::Send)?;
    Ok(stream::ExecuteStream::new(scope.response_receiver, |_, payload| response::Frame::decode(payload)))
}
