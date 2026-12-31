//! What a client's channel request frame carries for an agent container
//! run.

use std::error::Error;
use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::exec;
use crate::shared::containers::terminal;
use crate::shared::containers::enqueue;
use crate::shared::containers::{civilization, postgres, read, transfer, write_path};

/// What a caller asks a provider for while an agent container runs.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own bytes.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`Cancel`](Self::Cancel) |
/// | `1` | [`Filetree`](Self::Filetree) |
/// | `2` | [`Read`](Self::Read) |
/// | `3` | [`Write`](Self::Write) |
/// | `4` | [`Transfer`](Self::Transfer) |
/// | `5` | [`Postgres`](Self::Postgres) |
/// | `6` | unused |
/// | `7` | [`Enqueue`](Self::Enqueue) |
/// | `8` | unused |
/// | `9` | unused |
/// | `10` | unused |
/// | `11` | [`Exec`](Self::Exec) |
/// | `12` | [`TerminalOpen`](Self::TerminalOpen) |
/// | `13` | [`TerminalAttach`](Self::TerminalAttach) |
/// | `14` | [`TerminalStdin`](Self::TerminalStdin) |
/// | `15` | [`TerminalResize`](Self::TerminalResize) |
/// | `16` | [`TerminalClose`](Self::TerminalClose) |
/// | `17` | unused |
/// | `18` | [`Civilization`](Self::Civilization) |
/// | `19` | [`FiletreeCancel`](Self::FiletreeCancel) |
/// | `20` | [`ReadCancel`](Self::ReadCancel) |
/// | `21` | [`ExecCancel`](Self::ExecCancel) |
/// | `22` | [`TerminalDetach`](Self::TerminalDetach) |
/// | `23` | [`WriteCancel`](Self::WriteCancel) |
/// | `24` | [`TransferCancel`](Self::TransferCancel) |
/// | `25` | [`MemoryUsage`](Self::MemoryUsage) |
/// | `26` | [`DiskUsage`](Self::DiskUsage) |
///
/// The first seven tags are the same in every container scope — the
/// seventh unused in each, where an image's document was once asked
/// for and is now read on the image's own scope — in the same
/// order, so a reader of one is a reader of all; what follows is this
/// family's own exchange, and last this end's half of a civilization connection, which a
/// tool container's scope has under a tag of its own. Tag `9` is unused: it
/// once carried a mount made while the container ran, and it is never
/// given to another request. Tag `10` is unused: it once carried a feed of values to
/// the program, and it is never given to another request. Tag `17` is
/// unused: it once carried a request to a frontend of the program's,
/// which an agent container has none of, and it is never given to
/// another request. All of
/// them but the first reach INTO the
/// container, which is the thing a caller cannot dial: it runs on the
/// provider. That is the whole reason these channels open outward
/// from the client rather than the other way. What comes OUT of the
/// agent — its conversation — is no channel: it rides the scope's own
/// main stream.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// Cancel the run: stop the container. Tag `0`.
    ///
    /// # Its answer is a bare finish
    ///
    /// It is the scope's cancel, as [`cancel`](crate::wire::cancel)
    /// states one: it needs no room, and is acted on where it arrives.
    /// This channel is answered with a bare finish, and then comes the
    /// end of the SCOPE — a
    /// [`ResponseFinish`](crate::wire::frame::server::ServerFrame::ResponseFinish),
    /// after which nothing bearing this scope follows on any channel.
    ///
    /// # What it adds over closing the connection
    ///
    /// The scope IS the container's life, so dropping the connection
    /// stops it too. The difference is that a provider cannot tell a
    /// deliberate exit from a network that stopped answering, and has
    /// to wait to find out. This is unambiguous and immediate: a
    /// caller that says so is not gone, it is finished.
    ///
    Cancel,
    /// The container's filesystem, watched. Tag `1`.
    ///
    /// Carries nothing — the variant is bare — and the provider answers
    /// with a snapshot and then every change, for as long as the
    /// channel lives. See
    /// [`filetree`](crate::shared::containers::filetree).
    Filetree,
    /// One file, read out of the container. Tag `2`.
    ///
    /// See [`read`](crate::shared::containers::read) for why this is
    /// one file and never a directory.
    Read(read::request::Request),
    /// One file, written into the container. Tag `3`.
    ///
    /// Carries no content. The provider answers by opening a channel
    /// of its own asking for it — see
    /// [`write_path`](crate::shared::containers::write_path) for why
    /// it travels that direction, and
    /// [`write_bytes`](crate::shared::containers::write_bytes) for
    /// what comes back.
    Write(write_path::request::Request),
    /// One file, copied into another container. Tag `4`.
    ///
    /// The other container by its id, and the caller must be running
    /// it. The provider reads the file out of this
    /// container and writes it into that one on its own connections
    /// to the two proxies, and nothing of the file comes back here —
    /// one answer does. See
    /// [`transfer`](crate::shared::containers::transfer) for the rule.
    Transfer(transfer::request::Request),
    /// The caller's half of a database connection. Tag `5`.
    ///
    /// Opened once the caller has taken the provider's half, quoting
    /// the same connection; what comes back is everything the
    /// container wrote. See
    /// [`postgres`](crate::shared::containers::postgres) for the pair.
    Postgres(postgres::request::Postgres),
    /// A batch of messages for the agent, in order. Tag `7`.
    ///
    /// The one way into it: a batch with no loop running starts one,
    /// on its messages, and a batch while one runs joins its queue.
    /// Answered once — by an
    /// [`enqueue::response::Frame`](crate::shared::containers::enqueue::response::Frame)
    /// naming the batch's fate, whenever that is known — and then the
    /// finish. What the agent says in reply is the scope's main stream.
    /// See [`enqueue`](crate::shared::containers::enqueue).
    Enqueue(enqueue::request::Request),
    /// Run one command in the container, its output streamed: the
    /// provider opens an exec scope on the proxy and relays the stream,
    /// as [`exec`](crate::shared::containers::exec) states it. The
    /// channel's cancel, [`ExecCancel`](Self::ExecCancel), kills the
    /// command.
    Exec(exec::request::Request),
    /// Start a terminal the provider holds, answered by its id (see
    /// [`session`](crate::shared::containers::terminal::session)).
    TerminalOpen(terminal::open::Open),
    /// Stream a held terminal's output: its scrollback, then live.
    TerminalAttach(terminal::session::Id),
    /// Write bytes to a held terminal's stdin.
    TerminalStdin {
        /// The terminal.
        id: u32,
        /// What is written.
        bytes: Vec<u8>,
    },
    /// Set a held terminal's size.
    TerminalResize(terminal::session::Resize),
    /// Kill a held terminal's shell.
    TerminalClose(terminal::session::Id),
    /// A civilization connection the container's program opened, by the id
    /// the provider announced: this end's half of it. Tag `18`.
    ///
    /// What comes back on it is everything the PROGRAM sends, as
    /// [`civilization::client::Frame`](crate::shared::containers::civilization::client::Frame)s;
    /// its finish is the program's socket ended. See
    /// [`civilization`](crate::shared::containers::civilization) for the pair.
    Civilization(civilization::request::Civilization),
    /// Stop a file tree. Tag `19`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Filetree`](Self::Filetree): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    FiletreeCancel(u32),
    /// Stop a read. Tag `20`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Read`](Self::Read): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    ReadCancel(u32),
    /// Stop a command: it is killed, as its process group. Tag `21`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Exec`](Self::Exec): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    ExecCancel(u32),
    /// Stop following a terminal's output: the session, and its shell, live on, to be attached to again or closed by [`TerminalClose`](Self::TerminalClose). Tag `22`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`TerminalOpen`](Self::TerminalOpen) or [`TerminalAttach`](Self::TerminalAttach): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    TerminalDetach(u32),
    /// Stop a write: the content is asked for no further, and the file is as it was. Tag `23`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Write`](Self::Write): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    WriteCancel(u32),
    /// Stop a transfer: the file is read and written no further, and the destination is as it was. Tag `24`.
    ///
    /// Carries the number of the channel it stops, as this end chose it
    /// when it opened that channel with [`Transfer`](Self::Transfer): a `u32`, big-endian.
    /// It is that channel's cancel, as [`cancel`](crate::wire::cancel)
    /// states one:
    ///
    /// 1. It needs no room, and never waits.
    /// 2. The provider acts on it where it arrives: it sends nothing
    ///    more on the channel named but its finish, and answers this
    ///    one with a bare finish.
    /// 3. A cancel that names a channel already finished, or one never
    ///    opened, is answered with its finish and changes nothing.
    /// 4. A client that lets go of that channel's answer before its
    ///    finish sends it by itself.
    TransferCancel(u32),
    /// Ask how much memory the container is using. No body: there is
    /// nothing to say.
    ///
    /// Answered with exactly one
    /// [`usage::response::Frame`](crate::shared::containers::usage::response::Frame)
    /// — the count in bytes, `Unsupported` where the provider does not
    /// hold `memory_usage` out, or its error — and the channel's
    /// finish. It has no cancel: it is one answer, and soon. See
    /// [`usage`](crate::shared::containers::usage) for what is
    /// counted.
    MemoryUsage,
    /// Ask how much of its own disk the container is using: what it
    /// has written to its own writable layer. No body.
    ///
    /// Answered as [`MemoryUsage`](Self::MemoryUsage) is, `Unsupported`
    /// where the provider does not hold `disk_usage` out.
    DiskUsage,
}

/// Tag for [`Frame::Cancel`].
const CANCEL: u8 = 0;

/// Tag for [`Frame::Filetree`].
const FILETREE: u8 = 1;

/// Tag for [`Frame::Read`].
const READ: u8 = 2;

/// Tag for [`Frame::Write`].
const WRITE: u8 = 3;

/// Tag for [`Frame::Transfer`].
const TRANSFER: u8 = 4;

/// Tag for [`Frame::Postgres`].
const POSTGRES: u8 = 5;

/// Tag for [`Frame::Enqueue`].
const ENQUEUE: u8 = 7;

/// Tag for [`Frame::Exec`].
const EXEC: u8 = 11;

/// Tag for [`Frame::TerminalOpen`].
const TERMINAL_OPEN: u8 = 12;

/// Tag for [`Frame::TerminalAttach`].
const TERMINAL_ATTACH: u8 = 13;

/// Tag for [`Frame::TerminalStdin`].
const TERMINAL_STDIN: u8 = 14;

/// Tag for [`Frame::TerminalResize`].
const TERMINAL_RESIZE: u8 = 15;

/// Tag for [`Frame::TerminalClose`].
const TERMINAL_CLOSE: u8 = 16;

/// Tag for [`Frame::Civilization`].
const CIVILIZATION: u8 = 18;

/// Tag for [`Frame::FiletreeCancel`].
const FILETREE_CANCEL: u8 = 19;

/// Tag for [`Frame::ReadCancel`].
const READ_CANCEL: u8 = 20;

/// Tag for [`Frame::ExecCancel`].
const EXEC_CANCEL: u8 = 21;

/// Tag for [`Frame::TerminalDetach`].
const TERMINAL_DETACH: u8 = 22;

/// Tag for [`Frame::WriteCancel`].
const WRITE_CANCEL: u8 = 23;

/// Tag for [`Frame::TransferCancel`].
const TRANSFER_CANCEL: u8 = 24;

/// Tag for [`Frame::MemoryUsage`].
const MEMORY_USAGE: u8 = 25;

/// Tag for [`Frame::DiskUsage`].
const DISK_USAGE: u8 = 26;

/// What the request says of cancels: [`Frame::Cancel`] ends its scope,
/// and each of these channels is stopped by a cancel of its own —
/// a write, a transfer, a file tree, a read, a command, and a terminal's output, opened or attached.
pub const CANCELS: crate::wire::cancel::Cancels = crate::wire::cancel::Cancels::scope(CANCEL).with_channels(&[(WRITE, WRITE_CANCEL), (TRANSFER, TRANSFER_CANCEL), (FILETREE, FILETREE_CANCEL), (READ, READ_CANCEL), (EXEC, EXEC_CANCEL), (TERMINAL_OPEN, TERMINAL_DETACH), (TERMINAL_ATTACH, TERMINAL_DETACH)]);

impl Encode for Frame {
    /// The ordinary JSON failure, from whichever half has one.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        match self {
            Frame::Cancel => {
                out.extend_from_slice(&[CANCEL]);
                Ok(())
            }
            Frame::Filetree => {
                out.extend_from_slice(&[FILETREE]);
                Ok(())
            }
            Frame::Read(request) => {
                out.extend_from_slice(&[READ]);
                request.encode(out)
            }
            Frame::Write(request) => {
                out.extend_from_slice(&[WRITE]);
                request.encode(out)
            }
            Frame::Transfer(request) => {
                out.extend_from_slice(&[TRANSFER]);
                request.encode(out)
            }
            Frame::Postgres(request) => {
                out.extend_from_slice(&[POSTGRES]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::Enqueue(request) => {
                out.extend_from_slice(&[ENQUEUE]);
                request.encode(out)
            }
            Frame::Exec(request) => {
                out.extend_from_slice(&[EXEC]);
                request.encode(out)
            }
            Frame::TerminalOpen(size) => {
                out.extend_from_slice(&[TERMINAL_OPEN]);
                size.encode(out)
            }
            Frame::TerminalAttach(id) => {
                out.extend_from_slice(&[TERMINAL_ATTACH]);
                serde_json::to_writer(out, id)
            }
            Frame::TerminalStdin { id, bytes } => {
                out.extend_from_slice(&[TERMINAL_STDIN]);
                terminal::session::Stdin { id: *id, bytes }.encode(out).unwrap_or_else(|never| match never {});
                Ok(())
            }
            Frame::TerminalResize(resize) => {
                out.extend_from_slice(&[TERMINAL_RESIZE]);
                serde_json::to_writer(out, resize)
            }
            Frame::TerminalClose(id) => {
                out.extend_from_slice(&[TERMINAL_CLOSE]);
                serde_json::to_writer(out, id)
            }
            Frame::Civilization(request) => {
                out.extend_from_slice(&[CIVILIZATION]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::FiletreeCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(FILETREE_CANCEL, *channel));
                Ok(())
            }
            Frame::ReadCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(READ_CANCEL, *channel));
                Ok(())
            }
            Frame::ExecCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(EXEC_CANCEL, *channel));
                Ok(())
            }
            Frame::TerminalDetach(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(TERMINAL_DETACH, *channel));
                Ok(())
            }
            Frame::WriteCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(WRITE_CANCEL, *channel));
                Ok(())
            }
            Frame::TransferCancel(channel) => {
                out.extend_from_slice(&crate::wire::cancel::channel_cancel(TRANSFER_CANCEL, *channel));
                Ok(())
            }
            Frame::MemoryUsage => {
                out.extend_from_slice(&[MEMORY_USAGE]);
                Ok(())
            }
            Frame::DiskUsage => {
                out.extend_from_slice(&[DISK_USAGE]);
                Ok(())
            }
        }
    }
}

impl Decode<'_> for Frame {
    /// Several ways to fail, and the parses among them name which.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            CANCEL => Ok(Frame::Cancel),
            FILETREE => Ok(Frame::Filetree),
            READ => read::request::Request::decode(rest)
                .map(Frame::Read)
                .map_err(FrameError::Read),
            WRITE => write_path::request::Request::decode(rest)
                .map(Frame::Write)
                .map_err(FrameError::Write),
            TRANSFER => transfer::request::Request::decode(rest)
                .map(Frame::Transfer)
                .map_err(FrameError::Transfer),
            POSTGRES => postgres::request::Postgres::decode(rest)
                .map(Frame::Postgres)
                .map_err(FrameError::Postgres),
            ENQUEUE => enqueue::request::Request::decode(rest)
                .map(Frame::Enqueue)
                .map_err(FrameError::Enqueue),
            EXEC => exec::request::Request::decode(rest)
                .map(Frame::Exec)
                .map_err(FrameError::Exec),
            TERMINAL_OPEN => terminal::open::Open::decode(rest)
                .map(Frame::TerminalOpen)
                .map_err(FrameError::Terminal),
            TERMINAL_ATTACH => crate::wire::decode::json(rest)
                .map(Frame::TerminalAttach)
                .map_err(FrameError::Terminal),
            TERMINAL_STDIN => terminal::session::Stdin::decode(rest)
                .map(|stdin| Frame::TerminalStdin { id: stdin.id, bytes: stdin.bytes.to_vec() })
                .map_err(|_| FrameError::TerminalStdin),
            TERMINAL_RESIZE => crate::wire::decode::json(rest)
                .map(Frame::TerminalResize)
                .map_err(FrameError::Terminal),
            TERMINAL_CLOSE => crate::wire::decode::json(rest)
                .map(Frame::TerminalClose)
                .map_err(FrameError::Terminal),
            CIVILIZATION => civilization::request::Civilization::decode(rest)
                .map(Frame::Civilization)
                .map_err(FrameError::Civilization),
            FILETREE_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::FiletreeCancel).ok_or(FrameError::Cancel),
            READ_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::ReadCancel).ok_or(FrameError::Cancel),
            EXEC_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::ExecCancel).ok_or(FrameError::Cancel),
            TERMINAL_DETACH => crate::wire::cancel::channel_of(bytes).map(Frame::TerminalDetach).ok_or(FrameError::Cancel),
            WRITE_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::WriteCancel).ok_or(FrameError::Cancel),
            TRANSFER_CANCEL => crate::wire::cancel::channel_of(bytes).map(Frame::TransferCancel).ok_or(FrameError::Cancel),
            MEMORY_USAGE => Ok(Frame::MemoryUsage),
            DISK_USAGE => Ok(Frame::DiskUsage),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An agent container run channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's.
    UnknownTag(u8),
    /// The read request did not parse.
    Read(serde_json::Error),
    /// The write request did not parse.
    Write(serde_json::Error),
    /// The transfer request did not parse.
    Transfer(serde_json::Error),
    /// The connection id was not four bytes.
    Postgres(postgres::request::PostgresError),
    /// The enqueued message did not parse as JSON.
    Enqueue(serde_json::Error),
    /// The exec request did not parse.
    Exec(serde_json::Error),
    /// A terminal request did not parse.
    Terminal(serde_json::Error),
    /// A terminal's stdin held no id.
    TerminalStdin,
    /// The civilization connection's id was not four bytes.
    Civilization(civilization::request::CivilizationError),
    /// A channel's cancel that held no channel number.
    Cancel,
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Cancel => f.write_str("a channel cancel held no channel number"),
            FrameError::Empty => {
                f.write_str("agents run channel request frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown agents run channel request tag {tag}")
            }
            FrameError::Read(error) => {
                write!(f, "read request did not parse: {error}")
            }
            FrameError::Write(error) => {
                write!(f, "write request did not parse: {error}")
            }
            FrameError::Transfer(error) => {
                write!(f, "transfer request did not parse: {error}")
            }
            FrameError::Postgres(error) => write!(f, "{error}"),
            FrameError::Enqueue(error) => {
                write!(f, "enqueue request did not parse: {error}")
            }
            FrameError::Exec(error) => {
                write!(f, "exec request did not parse: {error}")
            }
            FrameError::Terminal(error) => {
                write!(f, "terminal request did not parse: {error}")
            }
            FrameError::TerminalStdin => f.write_str("terminal stdin held no id"),
            FrameError::Civilization(error) => write!(f, "{error}"),
        }
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FrameError::Cancel => None,
            FrameError::Read(error)
            | FrameError::Write(error)
            | FrameError::Transfer(error)
            | FrameError::Enqueue(error)
            | FrameError::Exec(error)
            | FrameError::Terminal(error) => Some(error),
            FrameError::Postgres(error) => Some(error),
            FrameError::Civilization(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) | FrameError::TerminalStdin => None,
        }
    }
}
