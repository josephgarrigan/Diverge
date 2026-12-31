//! What a server's response frame carries for an agent container run.

use std::fmt;

use super::AgenticLoopChunk;
use crate::wire::decode::{Decode, over};
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::response::Id;
use crate::shared::error::Error;

/// A run's answer: the container's id, then the agent's conversation
/// for as long as the scope lives, each loop of it bracketed by the
/// proxy's own word that it began and that it ended — or
/// a refusal, or a failure.
///
/// A payload leads with one byte saying which — `0` for
/// [`Id`](Self::Id), `6` for
/// [`Error`](Self::Error), `7` for [`Chunk`](Self::Chunk), `8` for
/// [`Active`](Self::Active), `9` for [`Inactive`](Self::Inactive), `10` for
/// [`Unsupported`](Self::Unsupported), `11` for
/// [`ProofFailed`](Self::ProofFailed) — and the rest is that
/// variant's own JSON, or nothing: the four bare words carry nothing
/// after the byte.
///
/// # The id, then the conversation
///
/// | the scope | means |
/// |-----------|-------|
/// | an id, then quiet, and stays open | the container is running, and no loop has run |
/// | an id, an active, then chunks, and stays open | the container is running, a loop is running, and the agent is speaking |
/// | …an active, chunks, an inactive, and stays open | that loop ran and ended; the agent is quiet until the next message |
/// | unsupported, then a finish | it never started: the provider runs no containers |
/// | proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
/// | an error, then a finish | it never came up, or it is gone |
/// | a finish, with no error | the run is over — a cancel, or the container's own end |
///
/// # The conversation is this stream
///
/// An agent container is one conversation, and this is where it is
/// read. Nothing opens a loop: an
/// [`enqueue`](crate::shared::containers::enqueue) with no loop
/// running starts one on its message, an enqueue while one runs joins
/// the queue, and either way what the agent says arrives here, chunk
/// by chunk, in order, as the proxy sent it. A message's user parts —
/// see [`user_parts`](super::user_parts) — mark it landing, and a
/// [`NotificationChunk`](super::NotificationChunk) with
/// [`is_fatal`](super::NotificationChunk::is_fatal) set marks a loop
/// that died. The tools family's stream carries the two words after
/// the id and nothing else: its own exchange answers on channels.
///
/// # The proxy marks the loop, and only the proxy can
///
/// A loop is one `POST /run` on the agent's server inside the
/// container: it begins when that call answers `2xx` and ends when the
/// event stream of that answer ends, however it ends. The proxy makes
/// the call, so the proxy is the one party that knows both moments,
/// and it says them on its begin stream — see
/// [the begin's frame](crate::container_proxy::outside::endpoints::agents::begin::server::response::Frame)
/// — which the provider relays here as [`Active`](Self::Active) before
/// the loop's first chunk and [`Inactive`](Self::Inactive) after its
/// last. Between an `Inactive` and the next `Active` the agent says
/// nothing; quiet between an `Active` and its `Inactive` is an agent
/// still working. So a caller knows whether the agent is busy from
/// the stream alone, and never guesses it from silence.
///
/// The tree and the files are still channels the caller opens, so a
/// caller that wants none of them pays for none of them. This stream
/// carries no readiness signal: a provider knows when a CONTAINER has
/// started, and that is not the same fact as the thing inside it
/// having bound its port. The channels find out, one exchange at a
/// time. The three facts are three things — the container up, which
/// is the id; the program reachable, which the channels learn; and a
/// loop running, which is `Active` — and none stands in for another.
///
/// # The tag is not decoration
///
/// [`AgenticLoopChunk`] is untagged and tells its own variants apart
/// by a `type` constant inside each one, while an [`Error`] is an
/// arbitrary JSON value — including, legitimately, an object with a
/// `type` field. The byte in front is what keeps a provider's error
/// text from being read as a chunk, and a failure from looking like
/// output. It is also what keeps `Active` and `Inactive` the proxy's
/// alone: a program's output is chunks, every one of them under the
/// chunk's byte, so no chunk a program writes, whatever its `type`,
/// is read as the proxy's word about the loop.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// The container's id. Tag `0`.
    ///
    /// Arrives once, whenever the provider has it. See [`Id`].
    Id(Id),
    /// A failure. Tag `6`.
    ///
    /// The container is not running and will not be — the image
    /// would not pull, the container would not start, whatever the
    /// provider knows. It is the one variant that ends the scope
    /// rather than adding to it. See
    /// [`shared::error::Error`](crate::shared::error::Error) for why
    /// it says so little. This is not a
    /// [`NotificationChunk`](super::NotificationChunk) with
    /// [`is_fatal`](super::NotificationChunk::is_fatal) set: that is
    /// part of the agent's OUTPUT, a loop saying it is over and why,
    /// and the scope goes on.
    Error(Error),
    /// One chunk of the agent's conversation. Tag `7`.
    ///
    /// After the id, zero or more, for as long as the scope lives, in
    /// the order the agent produced them and exactly as the proxy
    /// sent them; never before the id, never outside an
    /// [`Active`](Self::Active) and its [`Inactive`](Self::Inactive),
    /// and never after a finish. See [`AgenticLoopChunk`] for what
    /// one is.
    Chunk(AgenticLoopChunk),
    /// A loop began. Tag `8`, and nothing after it.
    ///
    /// The proxy's word that the agent's server took a message and is
    /// working: every chunk until the matching
    /// [`Inactive`](Self::Inactive) is this loop's. After the id,
    /// never twice without an `Inactive` between.
    Active,
    /// A loop ended. Tag `9`, and nothing after it.
    ///
    /// The proxy's word that the loop's stream ended — cleanly, or by
    /// dying; a loop that failed said so in a fatal notification chunk
    /// before this. The agent is quiet until the next message starts
    /// the next loop. Never without an [`Active`](Self::Active)
    /// before it.
    Inactive,
    /// The run was refused: the provider runs no containers — see
    /// `containers` of
    /// [`Capabilities`](crate::provider::endpoints::info::server::response::Capabilities).
    /// Tag `10`, and nothing after it.
    ///
    /// The first and only response of its scope; the finish follows.
    /// Nothing was fetched and nothing was deployed.
    Unsupported,
    /// The run was refused: the provider took the image from the
    /// caller, and the caller did not prove that it holds it — the
    /// nonce check of [`oci::prove`](crate::shared::containers::oci::prove)
    /// failed: a proof that differs from the provider's own, the empty
    /// finish, or a malformed answer. Tag `11`, and nothing after
    /// it.
    ///
    /// The first and only response of its scope; the finish follows.
    /// Nothing was run, and the provider removed what the attempt
    /// brought in.
    ProofFailed,
    /// What the program produced is over
    /// [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE), and is not sent. In the
    /// place of the first frame, it is the error the registration was
    /// refused with, and the last frame before the finish. After it, it is
    /// one chunk, and the conversation goes on. Tag `12`.
    ///
    /// One sent over the limit all the same is read as this.
    TooLarge,
}

/// Tag for [`Frame::Id`].
const ID: u8 = 0;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 6;

/// Tag for [`Frame::Chunk`]. Public, so a relay that carries a
/// chunk's JSON without reading it can frame it.
pub const CHUNK: u8 = 7;

/// Tag for [`Frame::Active`]. Public, so a relay writes the one byte
/// that is the whole frame.
pub const ACTIVE: u8 = 8;

/// Tag for [`Frame::Inactive`]. Public, so a relay writes the one
/// byte that is the whole frame.
pub const INACTIVE: u8 = 9;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 10;

/// Tag for [`Frame::ProofFailed`].
const PROOF_FAILED: u8 = 11;

/// Tag for [`Frame::TooLarge`].
const TOO_LARGE: u8 = 12;

impl Encode for Frame {
    /// One failure per variant that carries JSON; the three bare words
    /// cannot fail.
    type Error = FrameEncodeError;

    // Spelled out rather than `Self::Error`: this enum has a variant
    // called `Error`, so the associated type is ambiguous by that name.
    fn encode(
        &self,
        out: &mut Writer<'_>,
    ) -> Result<(), FrameEncodeError> {
        match self {
            Frame::TooLarge => {
                out.extend_from_slice(&[TOO_LARGE]);
                Ok(())
            }
            Frame::Id(id) => {
                out.extend_from_slice(&[ID]);
                serde_json::to_writer(out, id).map_err(FrameEncodeError::Id)
            }
            Frame::Error(error) => {
                out.extend_from_slice(&[ERROR]);
                error.encode(out).map_err(FrameEncodeError::Error)
            }
            Frame::Chunk(chunk) => {
                out.extend_from_slice(&[CHUNK]);
                serde_json::to_writer(out, chunk).map_err(FrameEncodeError::Chunk)
            }
            Frame::Active => {
                out.extend_from_slice(&[ACTIVE]);
                Ok(())
            }
            Frame::Inactive => {
                out.extend_from_slice(&[INACTIVE]);
                Ok(())
            }
            Frame::Unsupported => {
                out.extend_from_slice(&[UNSUPPORTED]);
                Ok(())
            }
            Frame::ProofFailed => {
                out.extend_from_slice(&[PROOF_FAILED]);
                Ok(())
            }
        }
    }
}

/// An agent container run response that could not be written.
#[derive(Debug)]
pub enum FrameEncodeError {
    /// The id did not serialize.
    Id(serde_json::Error),
    /// The error did not serialize.
    Error(serde_json::Error),
    /// The chunk did not serialize.
    Chunk(serde_json::Error),
}

impl fmt::Display for FrameEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameEncodeError::Id(error) => {
                write!(f, "container id did not serialize: {error}")
            }
            FrameEncodeError::Error(error) => {
                write!(f, "agents run error did not serialize: {error}")
            }
            FrameEncodeError::Chunk(error) => {
                write!(f, "agents run chunk did not serialize: {error}")
            }
        }
    }
}

impl std::error::Error for FrameEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameEncodeError::Id(error) => Some(error),
            FrameEncodeError::Error(error) => Some(error),
            FrameEncodeError::Chunk(error) => Some(error),
        }
    }
}

impl Decode<'_> for Frame {
    /// Ten ways to fail, and each names which variant failed.
    type Error = FrameError;

    // Spelled out for the same reason as `encode` above.
    fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if over(rest) {
            return Ok(Frame::TooLarge);
        }
        match *tag {
            TOO_LARGE => Ok(Frame::TooLarge),
            ID => crate::wire::decode::json(rest)
                .map(Frame::Id)
                .map_err(FrameError::Id),
            ERROR => Error::decode(rest)
                .map(Frame::Error)
                .map_err(FrameError::Error),
            CHUNK => crate::wire::decode::json(rest)
                .map(Frame::Chunk)
                .map_err(FrameError::Chunk),
            ACTIVE => Ok(Frame::Active),
            INACTIVE => Ok(Frame::Inactive),
            UNSUPPORTED => Ok(Frame::Unsupported),
            PROOF_FAILED => Ok(Frame::ProofFailed),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An agent container run response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's twelve.
    ///
    /// What a provider newer than its caller produces, which is the
    /// case the tag exists to make survivable: a reader that does not
    /// know a variant says so, rather than reading somebody else's
    /// bytes as its own.
    UnknownTag(u8),
    /// The id did not parse.
    Id(serde_json::Error),
    /// The error did not parse.
    Error(serde_json::Error),
    /// The chunk did not parse.
    Chunk(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => {
                f.write_str("agents run response frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown agents run response frame tag {tag}")
            }
            FrameError::Id(error) => {
                write!(f, "container id did not parse: {error}")
            }
            FrameError::Error(error) => {
                write!(f, "agents run error did not parse: {error}")
            }
            FrameError::Chunk(error) => {
                write!(f, "agents run chunk did not parse: {error}")
            }
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Id(error) => Some(error),
            FrameError::Error(error) => Some(error),
            FrameError::Chunk(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
