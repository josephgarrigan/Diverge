//! A running agent container, and everything a caller can do with
//! it.

use std::fmt;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::Stream;

use super::super::channel_request;
use super::{Exec, ExecStream, Filetree, FiletreeStream, Read, ReadStream, Transfer, WritePath};
use crate::wire::encode::{Encode, Writer};
use crate::provider::endpoints::containers::agents::run::server;
use crate::provider::endpoints::containers::client::answered::Enqueue;
use crate::provider::endpoints::containers::client::{ChannelStream, OpenError, Scoped, UnaryError, WaitError};
use crate::shared::containers::exec;
use crate::shared::containers::terminal;
use crate::shared::containers::usage;
use crate::provider::endpoints::containers::client::answered::Usage;
use crate::provider::endpoints::containers::client::answered::{TerminalDone, TerminalOpened, TerminalOutput};
use crate::shared::containers::{enqueue, read, transfer, write_path};

/// The scope a run opened, held for the container's life.
///
/// Every channel a caller may open into an agent container is a
/// method here: the tree watched, a file read or written, the queue's one verb,
/// and the cancel. What the agent says
/// is not: it is the [`ExecuteStream`](super::ExecuteStream) `execute` handed back
/// beside this. Each opens its own channel, so several may be in flight
/// at once. Clones share the scope, and [`wait`](Self::wait) on any
/// of them reports the same end.
///
/// # Dropping it does nothing; dropping the run's stream cancels
///
/// A handle is a way in, and any number of clones of it may be held:
/// dropping one sends nothing. What holds the run is its
/// [`ExecuteStream`](super::ExecuteStream): dropped before the run's
/// finish, it sends the run's cancel by itself, which stops the
/// container (see [`cancel`](crate::wire::cancel)). So ending a run is
/// [`cancel`](Self::cancel), letting go of its stream, or the
/// connection going. A channel's stream — a file tree, a read, a
/// command, a terminal's output — dropped before its finish sends that
/// channel's own cancel, and the run goes on.
#[derive(Debug, Clone)]
pub struct ExecuteHandle(Arc<Scoped>);

/// One channel request of this family, as its bytes.
fn payload(frame: &channel_request::Frame) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = Vec::new();
    frame.encode(&mut Writer::new(&mut bytes))?;
    Ok(bytes)
}

impl ExecuteHandle {
    pub(super) fn new(scoped: Arc<Scoped>) -> Self {
        ExecuteHandle(scoped)
    }

    /// The scope's number, as this end minted it.
    pub fn scope(&self) -> u32 {
        self.0.scope()
    }

    /// The run's end: `Ok` when the scope finishes as it should — a
    /// cancel, or the container's own end — and the provider's error
    /// when it ended that way. Resolves once and answers the same way
    /// again after.
    ///
    /// # It reads nothing
    ///
    /// The main stream is the conversation, and the
    /// [`ExecuteStream`](super::ExecuteStream) `execute` handed back is its reader.
    /// This waits for that reader to reach the end, so that no chunk
    /// is lost to a caller who only wanted to know the run is over; a
    /// caller that wants the end and not the conversation drains the
    /// chunks.
    pub async fn wait(&self) -> Result<(), WaitError<server::response::FrameError>> {
        self.0.ended().await
    }

    /// Cancel the run: stop the container. The channel this opens is
    /// answered with a bare finish; what follows is the scope's own
    /// finish, on [`wait`](Self::wait).
    pub async fn cancel(&self) -> Result<(), OpenError> {
        let payload = payload(&channel_request::Frame::Cancel).map_err(OpenError::Request)?;
        self.0.bare(&payload).await.map_err(OpenError::Send)
    }

    /// Watch the container's tree: a snapshot, then every change.
    pub async fn filetree(&self) -> Result<FiletreeStream, OpenError> {
        let payload = payload(&channel_request::Frame::Filetree).map_err(OpenError::Request)?;
        self.0.open::<Filetree>(&payload).await.map_err(OpenError::Send)
    }

    /// Read one file out of the container, as path components from
    /// its root.
    pub async fn read(&self, path: Vec<String>) -> Result<ReadStream, OpenError> {
        let payload = payload(&channel_request::Frame::Read(read::request::Request { path }))
            .map_err(OpenError::Request)?;
        self.0.open::<Read>(&payload).await.map_err(OpenError::Send)
    }

    /// Run one command in the container, its output streamed (see
    /// [`exec`](crate::shared::containers::exec)). Dropping the stream
    /// before its finish sends the channel's cancel, which kills the
    /// command.
    pub async fn exec(&self, command: exec::request::Request) -> Result<ExecStream, OpenError> {
        let payload = payload(&channel_request::Frame::Exec(command)).map_err(OpenError::Request)?;
        self.0.open::<Exec>(&payload).await.map_err(OpenError::Send)
    }

    /// Start a terminal the provider holds, and answer its id (see
    /// [`session`](crate::shared::containers::terminal::session)).
    pub async fn terminal_open(&self, size: terminal::open::Open) -> Result<u32, UnaryError<TerminalOpened>> {
        let payload = payload(&channel_request::Frame::TerminalOpen(size)).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalOpened>(&payload).await
    }

    /// Stream a held terminal's output: its scrollback, then live.
    /// Dropping the stream before its finish sends the detach; the
    /// terminal goes on.
    pub async fn terminal_attach(&self, id: u32) -> Result<ChannelStream<TerminalOutput>, OpenError> {
        let payload = payload(&channel_request::Frame::TerminalAttach(terminal::session::Id { id })).map_err(OpenError::Request)?;
        self.0.open::<TerminalOutput>(&payload).await.map_err(OpenError::Send)
    }

    /// Write bytes to a held terminal's stdin; resolves once written.
    pub async fn terminal_stdin(&self, id: u32, bytes: Vec<u8>) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalStdin { id, bytes }).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// Set a held terminal's size.
    pub async fn terminal_resize(&self, id: u32, cols: u16, rows: u16) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalResize(terminal::session::Resize { id, cols, rows })).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// Kill a held terminal's shell.
    pub async fn terminal_close(&self, id: u32) -> Result<(), UnaryError<TerminalDone>> {
        let payload = payload(&channel_request::Frame::TerminalClose(terminal::session::Id { id })).map_err(UnaryError::Request)?;
        self.0.unary::<TerminalDone>(&payload).await
    }

    /// How much memory the container is using, as the provider
    /// measures it now: the count, `Unsupported`, or its error.
    pub async fn memory_usage(&self) -> Result<usage::response::Frame, UnaryError<Usage>> {
        let payload = payload(&channel_request::Frame::MemoryUsage).map_err(UnaryError::Request)?;
        self.0.unary::<Usage>(&payload).await
    }

    /// How much of its own disk the container is using, as the
    /// provider measures it now: the count, `Unsupported`, or its
    /// error.
    pub async fn disk_usage(&self) -> Result<usage::response::Frame, UnaryError<Usage>> {
        let payload = payload(&channel_request::Frame::DiskUsage).map_err(UnaryError::Request)?;
        self.0.unary::<Usage>(&payload).await
    }

    /// Write one file into the container, whole, from `content`'s
    /// pieces; resolves when it is at the path. A piece that fails
    /// ends the content with an error the provider sees, and the
    /// provider's own answer is what comes back.
    pub async fn write<S, E>(&self, path: Vec<String>, content: S) -> Result<(), UnaryError<WritePath>>
    where
        S: Stream<Item = Result<Bytes, E>> + Send + 'static,
        E: fmt::Display + Send + 'static,
    {
        self.0
            .write::<WritePath, S, E>(
                move |write_id| {
                    payload(&channel_request::Frame::Write(write_path::request::Request {
                        write_id,
                        path,
                    }))
                },
                content,
            )
            .await
    }

    /// Copy one file out of this container into the container under
    /// `id`, at `destination`, without the bytes passing through here;
    /// resolves when it is at the destination. The caller must be
    /// running, or connected to, both containers, or the provider
    /// refuses.
    pub async fn transfer(&self, path: Vec<String>, id: String, destination: Vec<String>) -> Result<(), UnaryError<Transfer>> {
        let payload = payload(&channel_request::Frame::Transfer(transfer::request::Request { path, id, destination }))
            .map_err(UnaryError::Request)?;
        self.0.unary::<Transfer>(&payload).await
    }


    /// A batch of messages for the agent, in order — starting a loop
    /// when none runs, queued when one does — answered with its fate,
    /// every message's alike, whenever that is known, which may be
    /// long after the ask; nothing times it out. What the agent says
    /// arrives on the scope's main stream. The order is the batch's,
    /// and a caller that sends the next only once this is answered
    /// has its messages taken in the order it sent them: see
    /// [`enqueue::request::Request`].
    ///
    /// The request is whole: its `index` among the scope's enqueues,
    /// and its item — a batch of chat messages, which the lines above
    /// are about, or one structured decision, which starts a run of
    /// its own or joins an open one a decision started, and waits for
    /// any other run to end.
    pub async fn enqueue(&self, request: enqueue::request::Request) -> Result<enqueue::response::Frame, UnaryError<Enqueue>> {
        let payload = payload(&channel_request::Frame::Enqueue(request))
            .map_err(UnaryError::Request)?;
        self.0.unary::<Enqueue>(&payload).await
    }

}
