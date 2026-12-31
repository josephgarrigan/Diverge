//! What a client's request frame carries for a list.

use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};
use serde::{Deserialize, Serialize};

use crate::shared::relay::Relay;

use super::Filter;

/// Ask the civilization for the caller's tools, narrowed.
///
/// Everything but `arguments` is optional, and a request with nothing
/// else — `{"arguments":false}` on the wire — is every tool
/// of the caller's, each template without its arguments. The members
/// but `arguments` and `count` together are the filter. The civilization applies the filter, oldest
/// created first, and sends each tool it lets through as a
/// [`Listed`](crate::civilization::endpoints::tools::list::server::response::Listed),
/// and keeps sending as the tools, the agents that have them and what
/// runs change. The count keeps the
/// list to the first that many that match.
///
/// # Any one of, every one of
///
/// A member that lists candidates — `ids`, `owners`, `creators`,
/// `modes`, `scopes` — matches a tool that is of any one of them,
/// owned or made by any one of them, or of any one of their modes or
/// scopes; `agents` one that every one of them has. `all_tags`
/// matches a tool that carries every one of them, and `any_tags` one
/// that carries any one of them. An empty list is absent, and matches
/// every tool.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Frame {
    /// The justification for running this command: why it is being run, in
    /// the caller's words. Mostly for the caller's authorizer to read: see
    /// [`authorizer`](crate::civilization::authorizer). Absent, none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub justification: Option<String>,
    /// Served by another civilization: see [`Relay`]. Absent, served here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<Relay>,
    /// The filter: see [`Filter`]. Flattened, so its members are this
    /// object's own.
    #[serde(flatten)]
    pub filter: Filter,
    /// Whether the list carries each template's arguments. Required,
    /// `true` or `false`, and never supposed, so `{}` is no request.
    /// `true`, every template the list sends has its `arguments`;
    /// `false`, none has. Either is judged by the `list` alone.
    pub arguments: bool,
    /// How many tools the list is kept to, counting what matches
    /// and not what the filter reads: the first that many that match
    /// are the list, and one leaving that window is removed as one
    /// entering it is added. `0` is a list of nothing, told whole at
    /// once. Absent, no cap.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
}

/// This frame's tag among the scope-opening requests.
///
/// One byte at the front of the payload, which is what tells a reader
/// which request it holds. The frame layer does not discriminate them —
/// [`ClientFrame::Request`](crate::wire::frame::client::ClientFrame::Request)
/// is one type carrying bytes — so the distinction has to be in the
/// bytes, and each request owns the value that names it.
///
/// See the table in [`endpoints`](crate::civilization::endpoints) for the
/// whole allocation. The values are chosen across modules that do not
/// know about each other, so the table is the only place they can be
/// seen at once.
const TAG: u8 = 89;

/// JSON, as every request of the civilization's is: the filter's members,
/// each absent when it says nothing, so that a request that says
/// nothing is `{}`.
impl Encode for Frame {
    /// The ordinary JSON failure. The tag cannot fail.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        out.extend_from_slice(&[TAG]);
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Frame {
    /// Three ways to fail, and only one of them is JSON.
    type Error = FrameError;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        let (tag, rest) = bytes.split_first().ok_or(FrameError::Empty)?;
        if *tag != TAG {
            return Err(FrameError::UnexpectedTag(*tag));
        }
        serde_json::from_slice(rest).map_err(FrameError::Body)
    }
}

/// A tools list request frame that could not be read.
#[derive(Debug)]
pub enum FrameError {
    /// No bytes at all, so not even a tag.
    Empty,
    /// A tag naming some other request.
    ///
    /// A reader that dispatched on the tag will not see this. One that
    /// assumed which request it held, and was wrong, will — which is
    /// the point of checking a tag rather than skipping it.
    UnexpectedTag(u8),
    /// The request did not parse.
    Body(serde_json::Error),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Empty => f.write_str("tools list request frame is empty"),
            FrameError::UnexpectedTag(tag) => {
                write!(f, "expected tools list request tag {TAG}, found {tag}")
            }
            FrameError::Body(error) => {
                write!(f, "tools list request did not parse: {error}")
            }
        }
    }
}

impl std::error::Error for FrameError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FrameError::Body(error) => Some(error),
            FrameError::Empty | FrameError::UnexpectedTag(_) => None,
        }
    }
}
