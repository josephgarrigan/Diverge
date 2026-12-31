//! What a server's response frame carries for a tool container run.

use std::fmt;

use crate::wire::decode::{Decode, over};
use crate::wire::encode::{Encode, Writer};
use super::Id;
use crate::shared::error::Error;

/// A run's answer: the container's id, then the proxy's word whenever
/// the container goes active and inactive, for as long as the scope
/// lives — or a refusal, or a failure.
///
/// A payload leads with one byte saying which — `0` for
/// [`Id`](Self::Id), `6` for
/// [`Error`](Self::Error), `7` for [`Active`](Self::Active), `8` for
/// [`Inactive`](Self::Inactive), `9` for
/// [`Unsupported`](Self::Unsupported), `10` for
/// [`ProofFailed`](Self::ProofFailed) — and the rest is that
/// variant's own JSON, or nothing: the four bare words carry nothing
/// after the byte.
///
/// # The id, then the activity
///
/// | the scope | means |
/// |-----------|-------|
/// | an id, then quiet, and stays open | the container is running, and no exchange has been in flight |
/// | an id, an active, and stays open | the container is running and serving: one or more MCP exchanges are in flight |
/// | …an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
/// | unsupported, then a finish | it never started: the provider runs no containers |
/// | proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
/// | an error, then a finish | it never came up, or it is gone |
/// | a finish, with no error | the run is over — a cancel, or the container's own end |
///
/// # The proxy marks the activity, and only the proxy can
///
/// An exchange is one of the four MCP calls a caller opens into the
/// container — `tools/list`, `resources/list`, `tools/call`,
/// `resources/read`; notifications are no exchange. The proxy counts
/// them in flight and says so on its begin stream — see
/// [the begin's frame](crate::container_proxy::outside::endpoints::tools::begin::server::response::Frame)
/// — which the provider relays here as [`Active`](Self::Active) when
/// the count goes from none to one and [`Inactive`](Self::Inactive)
/// when it goes from one to none.
///
/// Everything else a caller reads from the container — the tree, the
/// family's own exchange — is a channel it opens, not this stream.
/// The id says that the container's program answered its
/// registration and that its MCP server answered the proxy's one
/// `server/discover` or, failing that, its one `initialize`,
/// since the name is read from that answer, and it says no more: a
/// provider knows when a CONTAINER has started, and not what the
/// thing inside it does after. The channels find
/// out, one exchange at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// The container's id, and its MCP server's name. Tag `0`.
    ///
    /// Arrives once, whenever the provider has it: after the
    /// container's program registered, since the name is read then.
    /// See [`Id`].
    Id(Id),
    /// A failure. Tag `6`.
    ///
    /// The container is not running and will not be — the image
    /// would not pull, the container would not start, whatever the
    /// provider knows. It is the one variant that ends the scope
    /// rather than adding to it. See
    /// [`shared::error::Error`](crate::shared::error::Error) for why
    /// it says so little.
    Error(Error),
    /// An exchange is in flight where none was. Tag `7`, and nothing
    /// after it.
    ///
    /// The proxy's word that the container is serving until the
    /// matching [`Inactive`](Self::Inactive). After the id, never
    /// twice without an `Inactive` between.
    Active,
    /// The last exchange in flight has been answered. Tag `8`, and
    /// nothing after it.
    ///
    /// The proxy's word that the container is idle. Never without an
    /// [`Active`](Self::Active) before it.
    Inactive,
    /// The run was refused: the provider runs no containers — see
    /// `containers` of
    /// [`Capabilities`](crate::provider::endpoints::info::server::response::Capabilities).
    /// Tag `9`, and nothing after it.
    ///
    /// The first and only response of its scope; the finish follows.
    /// Nothing was fetched and nothing was deployed.
    Unsupported,
    /// The run was refused: the provider took the image from the
    /// caller, and the caller did not prove that it holds it — the
    /// nonce check of [`oci::prove`](crate::shared::containers::oci::prove)
    /// failed: a proof that differs from the provider's own, the empty
    /// finish, or a malformed answer. Tag `10`, and nothing after
    /// it.
    ///
    /// The first and only response of its scope; the finish follows.
    /// Nothing was run, and the provider removed what the attempt
    /// brought in.
    ProofFailed,
    /// What the program registered with, its name or its error, is over
    /// [`MAX_VALUE_SIZE`](crate::MAX_VALUE_SIZE), and is not sent. The last
    /// frame before the finish. Tag `11`.
    ///
    /// One sent over the limit all the same is read as this.
    TooLarge,
}

/// Tag for [`Frame::Id`].
const ID: u8 = 0;

/// Tag for [`Frame::Error`].
const ERROR: u8 = 6;

/// Tag for [`Frame::Active`]. Public, so a relay writes the one byte
/// that is the whole frame.
pub const ACTIVE: u8 = 7;

/// Tag for [`Frame::Inactive`]. Public, so a relay writes the one
/// byte that is the whole frame.
pub const INACTIVE: u8 = 8;

/// Tag for [`Frame::Unsupported`].
const UNSUPPORTED: u8 = 9;

/// Tag for [`Frame::ProofFailed`].
const PROOF_FAILED: u8 = 10;

/// Tag for [`Frame::TooLarge`].
const TOO_LARGE: u8 = 11;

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

/// A tool container run response that could not be written.
#[derive(Debug)]
pub enum FrameEncodeError {
    /// The id did not serialize.
    Id(serde_json::Error),
    /// The error did not serialize.
    Error(serde_json::Error),
}

impl fmt::Display for FrameEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameEncodeError::Id(error) => {
                write!(f, "container id did not serialize: {error}")
            }
            FrameEncodeError::Error(error) => {
                write!(f, "tools run error did not serialize: {error}")
            }
        }
    }
}

impl std::error::Error for FrameEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameEncodeError::Id(error) => Some(error),
            FrameEncodeError::Error(error) => Some(error),
        }
    }
}

impl Decode<'_> for Frame {
    /// Nine ways to fail, and each names which variant failed.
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
            ACTIVE => Ok(Frame::Active),
            INACTIVE => Ok(Frame::Inactive),
            UNSUPPORTED => Ok(Frame::Unsupported),
            PROOF_FAILED => Ok(Frame::ProofFailed),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A tool container run response frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's.
    UnknownTag(u8),
    /// The id did not parse.
    Id(serde_json::Error),
    /// The error did not parse.
    Error(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => {
                f.write_str("tools run response frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown tools run response frame tag {tag}")
            }
            FrameError::Id(error) => {
                write!(f, "container id did not parse: {error}")
            }
            FrameError::Error(error) => {
                write!(f, "tools run error did not parse: {error}")
            }
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Id(error) => Some(error),
            FrameError::Error(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
