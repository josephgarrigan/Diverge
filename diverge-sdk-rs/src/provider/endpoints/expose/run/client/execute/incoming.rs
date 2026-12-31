//! One request the provider forwarded, and its two halves.

use std::fmt;

use bytes::Bytes;

use super::super::super::server::channel_request as announced;
use super::super::channel_request;
use crate::shared::containers::frontend::input::Input;
use crate::shared::containers::frontend::output;
use crate::shared::containers::frontend::request::Head;
use crate::shared::error::Error;
use crate::wire::client::handle::{Handle, SendError};
use crate::wire::decode::Decode as _;
use crate::wire::encode::{Encode, Writer};
use crate::wire::frame;

/// One HTTP request the provider forwarded on an exposure the
/// connector serves: its head, and what answers it.
///
/// It is answered one of three ways:
///
/// 1. [`take`](Self::take): the connector's half is opened, quoting
///    the id, and what comes back is the request's [`Body`] and the
///    [`Answer`] to give the response on.
/// 2. [`answer`](Self::answer): the [`Answer`] alone. The connector
///    opens no half, and the request's body is read by nobody.
/// 3. [`decline`](Self::decline): the provider's half is finished with
///    no response.
///
/// Dropped with none of the three, it declines.
#[derive(Debug)]
pub struct Incoming {
    /// The request's id: what the connector's half quotes.
    pub request_id: u32,
    /// The request's head. Its path is what follows the exposure's
    /// path in the URL, query included.
    pub head: Head,
    answer: Answer,
}

impl Incoming {
    pub(super) fn new(handle: Handle, scope: u32, channel: u32, announced: announced::Frame) -> Self {
        Incoming {
            request_id: announced.request_id,
            head: announced.head,
            answer: Answer { handle, scope, channel, finished: false },
        }
    }

    /// Take the request: open the connector's half, and hand back the
    /// body and the answer. A half that cannot open — the scope over,
    /// or the connection — is the error, and the request is declined.
    pub async fn take(self) -> Result<(Body, Answer), SendError> {
        let mut payload = Vec::new();
        channel_request::Frame::Request(self.request_id)
            .encode(&mut Writer::new(&mut payload))
            .unwrap_or_else(|error| match error {});
        let half = self.answer.handle.send_channel_request(self.answer.scope, &payload).await?;
        Ok((Body { receiver: half.response_receiver, over: false }, self.answer))
    }

    /// The answer alone, with no half opened: the request's body is
    /// read by nobody.
    pub fn answer(self) -> Answer {
        self.answer
    }

    /// Decline the request: the provider's half finished with no
    /// response.
    pub async fn decline(self) {
        let _ = self.answer.finish().await;
    }
}

/// One piece of a forwarded request's body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// A piece of the request's body, or, after a `101`, of what the
    /// caller sends.
    Body(Bytes),
    /// The body is whole: nothing follows it but the channel's finish.
    End,
}

/// The body of a forwarded request: the connector's half, read.
///
/// Dropping it sends nothing: the half has no cancel of its own. The
/// provider ends it at the request's end, which the [`Answer`]'s
/// finish is.
#[derive(Debug)]
pub struct Body {
    receiver: crate::wire::credit::Receiver,
    over: bool,
}

impl Body {
    /// The next piece, or `None` at the half's finish. A finish that
    /// no [`Piece::End`] precedes is the caller gone.
    pub async fn next(&mut self) -> Option<Piece> {
        if self.over {
            return None;
        }
        while let Some(bytes) = self.receiver.recv().await {
            let Ok(frame::server::ServerFrame::ChannelResponse { payload, .. }) = frame::server::ServerFrame::decode(&bytes) else {
                break;
            };
            match Input::decode(payload) {
                Ok(Input::Body(piece)) => return Some(Piece::Body(bytes.slice_ref(piece))),
                Ok(Input::End) => return Some(Piece::End),
                // A provider sends no cancel, and a frame that is none
                // of the three is not read as one of them.
                Ok(Input::Cancel) => {}
                // A piece over the size of one, or none this knows: the
                // body ends there, without its end.
                Err(_) => break,
            }
        }
        self.over = true;
        None
    }
}

/// The response to a forwarded request: the provider's half, answered.
///
/// One [`head`](Self::head), then any number of [`body`](Self::body);
/// or one [`error`](Self::error) alone; then [`finish`](Self::finish).
/// A finish that no head precedes declines the request.
///
/// # Dropping it finishes
///
/// An answer dropped before its finish is finished on a task of its
/// own, so that no request is left waiting on an answer nobody holds.
pub struct Answer {
    handle: Handle,
    scope: u32,
    channel: u32,
    finished: bool,
}

impl Answer {
    /// The response's head: its status and its headers. First, and
    /// once.
    pub async fn head(&self, head: output::Head) -> Result<(), SendError> {
        self.send(&output::Frame::Head(head)).await
    }

    /// A piece of the response's body, or, after a `101`, of what goes
    /// to the caller.
    pub async fn body(&self, bytes: &[u8]) -> Result<(), SendError> {
        self.send(&output::Frame::Body(bytes)).await
    }

    /// No response, and why; or, after a head, the body broken off.
    /// Last before the finish.
    pub async fn error(&self, error: Error) -> Result<(), SendError> {
        self.send(&output::Frame::Error(error)).await
    }

    /// Resolves once the answer is over before its own finish: the
    /// scope finished or was cancelled, or the connection ended. What
    /// an answer that follows a source of its own waits on beside that
    /// source.
    pub async fn over(&self) {
        self.handle.answer_over(self.scope, self.channel).await;
    }

    /// End the answer: the response is whole, or, with no head sent,
    /// the request is declined.
    pub async fn finish(mut self) -> Result<(), SendError> {
        self.finished = true;
        self.handle.send_channel_response_finish(self.scope, self.channel).await
    }

    async fn send(&self, frame: &output::Frame<'_>) -> Result<(), SendError> {
        let mut payload = Vec::new();
        // A head and an error are plain data, which serializes.
        if frame.encode(&mut Writer::new(&mut payload)).is_err() {
            return Ok(());
        }
        self.handle.send_channel_response(self.scope, self.channel, &payload).await
    }
}

impl Drop for Answer {
    /// The finish, where it was never sent, on a task of its own: a
    /// drop cannot await. With no runtime there is nothing left to
    /// finish for.
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let handle = self.handle.clone();
            let (scope, channel) = (self.scope, self.channel);
            runtime.spawn(async move {
                let _ = handle.send_channel_response_finish(scope, channel).await;
            });
        }
    }
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Answer")
            .field("scope", &self.scope)
            .field("channel", &self.channel)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}
