//! What a server's channel request frame carries for an agent container
//! run.

use std::fmt;

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use crate::shared::containers::{civilization, oci, postgres, registration, write_bytes};
use crate::shared::mcp;

/// What a provider asks a caller for while an agent container runs.
///
/// A payload leads with one byte saying which, and the rest is that
/// variant's own bytes.
///
/// | tag | asks for |
/// |-----|----------|
/// | `0` | [`OciManifest`](Self::OciManifest) |
/// | `1` | [`OciBlob`](Self::OciBlob) |
/// | `2` | [`OciHas`](Self::OciHas) |
/// | `3` | [`Registration`](Self::Registration) |
/// | `4` | [`Write`](Self::Write) |
/// | `5` | [`Postgres`](Self::Postgres) |
/// | `6` | [`McpListTools`](Self::McpListTools) |
/// | `7` | [`McpListResources`](Self::McpListResources) |
/// | `8` | [`McpCallTool`](Self::McpCallTool) |
/// | `9` | [`McpReadResource`](Self::McpReadResource) |
/// | `10` | [`McpNotifications`](Self::McpNotifications) |
/// | `11` | unused |
/// | `12` | unused |
/// | `13` | unused |
/// | `14` | unused |
/// | `15` | unused |
/// | `16` | unused |
/// | `17` | unused |
/// | `18` | unused |
/// | `19` | unused |
/// | `20` | [`OciProve`](Self::OciProve) |
/// | `21` | [`Civilization`](Self::Civilization) |
///
/// Thirteen. Six are the provider's own asks — whether the caller
/// holds an image, its manifest and blobs, the container's
/// registration, a write's content, and the proof that the caller
/// holds the image, numbered last because it came last — and the
/// rest are the CONTAINER's, relayed: its database connections, its tool calls
/// outward to the caller's MCP servers, and its civilization connection,
/// numbered after the proof because it came after. The unused tags once
/// carried what a mount asked of the caller, and are never given to
/// another request.
#[derive(Debug, Clone, PartialEq)]
pub enum Frame<'a> {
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
    /// Register the container: deploy the dependencies it declared,
    /// and hold it to the permissions it declared. Tag `3`.
    ///
    /// Opened once, after the proxy's `Begun` carried a non-empty
    /// list of dependencies or of permissions, and before the id; answered once,
    /// deployed or why not, and the id follows a deploy. See
    /// [`registration`](crate::shared::containers::registration).
    Registration(registration::request::Request<'a>),
    /// Send the content for a write. Tag `4`.
    ///
    /// Opened in answer to a write the caller started. A write cannot
    /// carry its own content — only a responder can finish a channel —
    /// so the bytes travel as responses on this one. See
    /// [`write_bytes`](crate::shared::containers::write_bytes).
    Write(write_bytes::request::Request),
    /// The provider's half of a database connection the container
    /// opened. Tag `5`.
    ///
    /// An id the provider minted, and the scope the container's
    /// driver dialled: the caller takes the scope from here. What
    /// comes back is everything the database says; the caller opens
    /// the other half, or declines. See
    /// [`postgres`](crate::shared::containers::postgres).
    Postgres(postgres::request::Connect),
    /// What tools the caller's servers have. Tag `6`.
    ///
    /// The container asking OUTWARD: an agent's tool calls go to
    /// servers that live with the caller, so the five exchanges in
    /// [`shared::mcp`](crate::shared::mcp) travel this direction too.
    McpListTools(mcp::list_tools::request::Request),
    /// What resources they have. Tag `7`.
    McpListResources(mcp::list_resources::request::Request),
    /// Run one of their tools. Tag `8`.
    McpCallTool(mcp::call_tool::request::Request),
    /// Read one of their resources. Tag `9`.
    McpReadResource(mcp::read_resource::request::Request),
    /// Everything they say on their own account. Tag `10`.
    McpNotifications(mcp::notifications::request::Request),
    /// The proof that the caller holds the image it supplied: the
    /// nonce check. Tag `20`.
    ///
    /// Opened last, once, whenever the provider took the run's image
    /// from the caller — whether or not it pulled any byte of it — and
    /// never for an image from the caller's Store or from a registry.
    /// Answered with one frame of 32 bytes, or the empty finish for
    /// not held; a proof that differs from the provider's own fails
    /// the run with `ProofFailed`. See
    /// [`oci::prove`](crate::shared::containers::oci::prove).
    OciProve(oci::prove::request::Request),
    /// A civilization connection the program opened, by the id the provider
    /// minted. Tag `21`.
    ///
    /// This half is the proxy's, relayed under an id of the provider's.
    /// What comes back on it is everything the CIVILIZATION says, as
    /// [`civilization::server::Frame`](crate::shared::containers::civilization::server::Frame)s;
    /// its finish is the connection closed, and an empty finish is the
    /// connection declined. See
    /// [`civilization`](crate::shared::containers::civilization) for the pair.
    Civilization(civilization::request::Civilization),
}

/// Tag for [`Frame::OciManifest`].
const OCI_MANIFEST: u8 = 0;

/// Tag for [`Frame::OciBlob`].
const OCI_BLOB: u8 = 1;

/// Tag for [`Frame::OciHas`].
const OCI_HAS: u8 = 2;

/// Tag for [`Frame::Registration`].
const REGISTRATION: u8 = 3;

/// Tag for [`Frame::Write`].
const WRITE: u8 = 4;

/// Tag for [`Frame::Postgres`].
const POSTGRES: u8 = 5;

/// Tag for [`Frame::McpListTools`].
const MCP_LIST_TOOLS: u8 = 6;

/// Tag for [`Frame::McpListResources`].
const MCP_LIST_RESOURCES: u8 = 7;

/// Tag for [`Frame::McpCallTool`].
const MCP_CALL_TOOL: u8 = 8;

/// Tag for [`Frame::McpReadResource`].
const MCP_READ_RESOURCE: u8 = 9;

/// Tag for [`Frame::McpNotifications`].
const MCP_NOTIFICATIONS: u8 = 10;

/// Tag for [`Frame::OciProve`].
const OCI_PROVE: u8 = 20;

/// Tag for [`Frame::Civilization`].
const CIVILIZATION: u8 = 21;

impl Encode for Frame<'_> {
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
            Frame::Registration(request) => {
                out.extend_from_slice(&[REGISTRATION]);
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
            Frame::McpListTools(request) => {
                out.extend_from_slice(&[MCP_LIST_TOOLS]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::McpListResources(request) => {
                out.extend_from_slice(&[MCP_LIST_RESOURCES]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::McpCallTool(request) => {
                out.extend_from_slice(&[MCP_CALL_TOOL]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::McpReadResource(request) => {
                out.extend_from_slice(&[MCP_READ_RESOURCE]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::McpNotifications(request) => {
                out.extend_from_slice(&[MCP_NOTIFICATIONS]);
                request.encode(out).map_err(|error| match error {})
            }
            Frame::OciProve(request) => {
                out.extend_from_slice(&[OCI_PROVE]);
                request.encode(out).map_err(FrameEncodeError::Json)
            }
            Frame::Civilization(request) => {
                out.extend_from_slice(&[CIVILIZATION]);
                request.encode(out).map_err(|error| match error {})
            }
        }
    }
}

/// An agent container run channel request that could not be written.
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

impl<'a> Decode<'a> for Frame<'a> {
    /// Several ways to fail, and each names which ask it was.
    type Error = FrameError;

    fn decode(bytes: &'a [u8]) -> Result<Self, Self::Error> {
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
            REGISTRATION => registration::request::Request::decode(rest)
                .map(Frame::Registration)
                .map_err(FrameError::Registration),
            WRITE => write_bytes::request::Request::decode(rest)
                .map(Frame::Write)
                .map_err(FrameError::Write),
            POSTGRES => postgres::request::Connect::decode(rest)
                .map(Frame::Postgres)
                .map_err(FrameError::Postgres),
            MCP_LIST_TOOLS => mcp::list_tools::request::Request::decode(rest)
                .map(Frame::McpListTools)
                .map_err(FrameError::McpParams),
            MCP_LIST_RESOURCES => {
                mcp::list_resources::request::Request::decode(rest)
                    .map(Frame::McpListResources)
                    .map_err(FrameError::McpParams)
            }
            MCP_CALL_TOOL => mcp::call_tool::request::Request::decode(rest)
                .map(Frame::McpCallTool)
                .map_err(FrameError::McpParams),
            MCP_READ_RESOURCE => {
                mcp::read_resource::request::Request::decode(rest)
                    .map(Frame::McpReadResource)
                    .map_err(FrameError::McpParams)
            }
            MCP_NOTIFICATIONS => Ok(Frame::McpNotifications(
                mcp::notifications::request::Request::decode(rest)
                    .unwrap_or_else(|error| match error {}),
            )),
            OCI_PROVE => oci::prove::request::Request::decode(rest)
                .map(Frame::OciProve)
                .map_err(FrameError::Oci),
            CIVILIZATION => civilization::request::Civilization::decode(rest)
                .map(Frame::Civilization)
                .map_err(FrameError::Civilization),
            tag => Err(FrameError::UnknownTag(tag)),
        }
    }
}

/// An agent container run channel request that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag that is none of this frame's twenty-two.
    UnknownTag(u8),
    /// An image ask did not parse.
    Oci(serde_json::Error),
    /// The registration did not parse.
    Registration(serde_json::Error),
    /// The write content request did not decode.
    Write(write_bytes::request::RequestError),
    /// The connection id was not four bytes.
    Postgres(postgres::request::ConnectError),
    /// The civilization connection's id was not four bytes.
    Civilization(civilization::request::CivilizationError),
    /// One of the five MCP exchanges' params did not parse.
    ///
    /// One variant for five tags, because they fail the same way and
    /// the tag already said which was meant.
    McpParams(serde_json::Error),
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrameError::Empty => {
                f.write_str("agents run channel request frame is empty")
            }
            FrameError::UnknownTag(tag) => {
                write!(f, "unknown agents run channel request tag {tag}")
            }
            FrameError::Oci(error) => {
                write!(f, "image ask did not parse: {error}")
            }
            FrameError::Registration(error) => {
                write!(f, "registration did not parse: {error}")
            }
            FrameError::Write(error) => {
                write!(f, "write content request did not decode: {error}")
            }
            FrameError::Postgres(error) => write!(f, "{error}"),
            FrameError::Civilization(error) => write!(f, "{error}"),
            FrameError::McpParams(error) => {
                write!(f, "mcp request params did not parse: {error}")
            }
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Oci(error)
            | FrameError::Registration(error)
            | FrameError::McpParams(error) => Some(error),
            FrameError::Write(error) => Some(error),
            FrameError::Postgres(error) => Some(error),
            FrameError::Civilization(error) => Some(error),
            FrameError::Empty | FrameError::UnknownTag(_) => None,
        }
    }
}
