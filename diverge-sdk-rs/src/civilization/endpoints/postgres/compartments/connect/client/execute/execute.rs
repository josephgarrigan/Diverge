//! Opening the scope, what the database says, and the way in.

use super::super::super::server::response;
use super::super::{channel_request, request};
use crate::civilization::client::{one_shot, stream};
use crate::wire::client::handle::{Handle, SendError};
use crate::wire::encode::{Encode, Writer};

/// Why the scope did not open.
pub type OpenError = stream::OpenError<serde_json::Error>;

/// The civilization's answers, in order, until the finish.
pub type ExecuteStream = stream::ExecuteStream<response::Frame, response::FrameError>;

/// Open the connection: what the database says, and the handle that
/// writes to it and closes it. Dropping the stream before its finish
/// sends the cancel, which ends the session too.
pub async fn execute(handle: &Handle, request: &request::Frame) -> Result<(ExecuteStream, Connection), OpenError> {
    let scope = one_shot::open::<request::Frame, ()>(handle, request).await.map_err(OpenError::from)?;
    let connection = Connection { handle: handle.clone(), scope: scope.scope };
    Ok((stream::ExecuteStream::new(scope.response_receiver, response::decode), connection))
}

/// The way into an open connection: each call one channel request on
/// the scope.
#[derive(Debug, Clone)]
pub struct Connection {
    handle: Handle,
    scope: u32,
}

impl Connection {
    /// The scope's number, for a caller that keeps its own books.
    pub fn scope(&self) -> u32 {
        self.scope
    }

    /// Send `bytes` of the frontend protocol toward the database;
    /// resolves once the civilization has taken them. The next is sent once
    /// this resolves, which keeps them in order.
    pub async fn send(&self, bytes: &[u8]) -> Result<(), SendError> {
        self.request(&channel_request::Frame::Bytes(bytes), true).await
    }

    /// End the session. Returns once the request is written; the
    /// scope's finish, which is the civilization's answer to it, arrives on
    /// the stream.
    pub async fn close(&self) -> Result<(), SendError> {
        self.request(&channel_request::Frame::Close, false).await
    }

    async fn request(&self, frame: &channel_request::Frame<'_>, wait: bool) -> Result<(), SendError> {
        let mut payload = Vec::new();
        // Neither variant can fail to encode.
        let _ = frame.encode(&mut Writer::new(&mut payload));
        let mut channel = self.handle.send_channel_request(self.scope, &payload).await?;
        if wait {
            while channel.response_receiver.recv().await.is_some() {}
        }
        Ok(())
    }
}
