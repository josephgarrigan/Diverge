//! What a server's channel request frame carries for a tool container
//! run.

use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::{civilization, oci, postgres, write_bytes};

/// What a provider asks a caller for while a tool container runs.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own bytes.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`OciManifest`](Self::OciManifest) |
/// | `1` | [`OciBlob`](Self::OciBlob) |
/// | `2` | [`OciHas`](Self::OciHas) |
/// | `3` | [`Write`](Self::Write) |
/// | `4` | [`Postgres`](Self::Postgres) |
/// | `5` | [`Civilization`](Self::Civilization) |
/// | `6` | unused |
/// | `7` | unused |
/// | `8` | unused |
/// | `9` | unused |
/// | `10` | unused |
/// | `11` | unused |
/// | `12` | unused |
/// | `13` | unused |
/// | `14` | unused |
/// | `15` | unused |
/// | `16` | [`OciProve`](Self::OciProve) |
///
/// Seven. Five are the provider's own asks — whether the caller
/// holds an image, its manifest and blobs, a write's content, and the
/// proof that the caller holds the image, the last numbered after the
/// rest because it came last — and the rest are the CONTAINER's, relayed:
/// its database connections and its civilization connection. The unused
/// tags once carried what a mount asked of the caller and a tool
/// container's registration, and are never given to another
/// request. No tool call outward: a tool container makes none, and only
/// an agent container asks the caller's MCP servers.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame {
    /// A manifest of the run's image, by digest. Tag `0`.
    ///
    /// Opened when the provider takes the image from the caller, and
    /// opened by the container RUNTIME's appetite rather
    /// than the provider's: the provider's registry serves the pull,
    /// and a manifest its store does not hold becomes one of these.
    /// See [`oci`](crate::shared::containers::oci).
    OciManifest(oci::manifest::request::Request),
    /// A blob of the run's image, by digest. Tag `1`.
    ///
    /// The other half of a pull; see
    /// [`oci`](crate::shared::containers::oci).
    OciBlob(oci::blob::request::Request),
    /// Whether the caller holds an image, and under what name. Tag
    /// `2`.
    ///
    /// Carries the run's own
    /// [`Image`](crate::shared::containers::request::Image), its
    /// digest and its references. Opened by a provider that would take
    /// the image from the caller, before it asks for anything of it;
    /// see [`oci::has`](crate::shared::containers::oci::has).
    OciHas(oci::has::request::Request),
    /// Send the content for a write. Tag `3`.
    ///
    /// Opened in answer to a write the caller started. A write cannot
    /// carry its own content — only a responder can finish a channel —
    /// so the bytes travel as responses on this one. See
    /// [`write_bytes`](crate::shared::containers::write_bytes).
    Write(write_bytes::request::Request),
    /// The provider's half of a database connection the container
    /// opened. Tag `4`.
    ///
    /// An id the provider minted, and the scope the container's
    /// driver dialled: the caller takes the scope from here. What
    /// comes back is everything the database says; the caller opens
    /// the other half, or declines. See
    /// [`postgres`](crate::shared::containers::postgres).
    Postgres(postgres::request::Connect),
    /// A civilization connection the program opened, by the id the provider
    /// minted. Tag `5`.
    ///
    /// This half is the proxy's, relayed under an id of the provider's.
    /// What comes back on it is everything the CIVILIZATION says, as
    /// [`civilization::server::Frame`](crate::shared::containers::civilization::server::Frame)s;
    /// its finish is the connection closed, and an empty finish is the
    /// connection declined. See
    /// [`civilization`](crate::shared::containers::civilization) for the pair.
    Civilization(civilization::request::Civilization),
    /// The proof that the caller holds the image it supplied: the
    /// nonce check. Tag `16`.
    ///
    /// Opened last, once, whenever the provider took the run's image
    /// from the caller — whether or not it pulled any byte of it — and
    /// never for an image from the caller's Store or from a registry.
    /// Answered with one frame of 32 bytes, or the empty finish for
    /// not held; a proof that differs from the provider's own fails
    /// the run with `ProofFailed`. See
    /// [`oci::prove`](crate::shared::containers::oci::prove).
    OciProve(oci::prove::request::Request),
}

/// Tag for [`Frame::OciManifest`].
const OCI_MANIFEST: u8 = 0;

/// Tag for [`Frame::OciBlob`].
const OCI_BLOB: u8 = 1;

/// Tag for [`Frame::OciHas`].
const OCI_HAS: u8 = 2;

/// Tag for [`Frame::Write`].
const WRITE: u8 = 3;

/// Tag for [`Frame::Postgres`].
const POSTGRES: u8 = 4;

/// Tag for [`Frame::Civilization`].
const CIVILIZATION: u8 = 5;

/// Tag for [`Frame::OciProve`].
const OCI_PROVE: u8 = 16;

impl Encode for Frame {
    /// The JSON failure from the asks that are JSON; everything else is bytes copied.
    type Error = FrameEncodeError;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), FrameEncodeError> {
        match self {
            Frame::OciManifest(request) => {
                out.extend_from_slice(&[OCI_MANIFEST]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::OciBlob(request) => {
                out.extend_from_slice(&[OCI_BLOB]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::OciHas(request) => {
                out.extend_from_slice(&[OCI_HAS]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::Write(request) => {
                out.extend_from_slice(&[WRITE]);
                // Its error is `Infallible`, and an empty match on one
                // is how you say so: there is no value to handle.
                request.encode(out).map_err(|error| match error {})
            }
            Frame::Postgres(request) => {
                out.extend_from_slice(&[POSTGRES]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::Civilization(request) => {
                out.extend_from_slice(&[CIVILIZATION]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::OciProve(request) => {
                out.extend_from_slice(&[OCI_PROVE]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
        }
    }
}

/// A tool container run channel request that could not be written.
#[derive(Debug)]
pub enum FrameEncodeError {
    /// A JSON ask did not serialize.
    Json(serde_json::Error),
}

impl fmt::Display for FrameEncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameEncodeError::Json(error) => {
                write!(f, "channel request did not serialize: {error}")
            }
        }
    }
}

impl std::error::Error for FrameEncodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameEncodeError::Json(error) => Some(error),
        }
    }
}

impl Decode<'_> for Frame {
    /// Several ways to fail, and each names which ask it was.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        match *tag {
            OCI_MANIFEST => oci::manifest::request::Request::decode(rest)
                .map(Frame::OciManifest)
                .map_err(FrameError::Oci),
            OCI_BLOB => oci::blob::request::Request::decode(rest)
                .map(Frame::OciBlob)
                .map_err(FrameError::Oci),
            OCI_HAS => oci::has::request::Request::decode(rest)
                .map(Frame::OciHas)
                .map_err(FrameError::Oci),
            WRITE => write_bytes::request::Request::decode(rest)
                .map(Frame::Write)
                .map_err(FrameError::Write),
            POSTGRES => postgres::request::Connect::decode(rest)
                .map(Frame::Postgres)
                .map_err(FrameError::Postgres),
            CIVILIZATION => civilization::request::Civilization::decode(rest)
                .map(Frame::Civilization)
                .map_err(FrameError::Civilization),
            OCI_PROVE => oci::prove::request::Request::decode(rest)
                .map(Frame::OciProve)
                .map_err(FrameError::Oci),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// A tool container run channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's eight.
    UnknownTag(u8),
    /// An image ask did not parse.
    Oci(serde_json::Error),
    /// The write content request did not decode.
    Write(write_bytes::request::RequestError),
    /// The connection id was not four bytes.
    Postgres(postgres::request::ConnectError),
    /// The civilization connection's id was not four bytes.
    Civilization(civilization::request::CivilizationError),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => {
                f.write_str("tools run channel request frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown tools run channel request tag {tag}")
            }
            FrameError::Oci(error) => {
                write!(f, "image ask did not parse: {error}")
            }
            FrameError::Write(error) => {
                write!(f, "write content request did not decode: {error}")
            }
            FrameError::Postgres(error) => write!(f, "{error}"),
            FrameError::Civilization(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Civilization(error) => Some(error),
            FrameError::Oci(error) => Some(error),
            FrameError::Write(error) => Some(error),
            FrameError::Postgres(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
