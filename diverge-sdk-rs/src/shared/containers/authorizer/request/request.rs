//! The question.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::civilization::creator::Creator;
use crate::wire::decode::Decode;
use crate::wire::encode::{Encode, Writer};

/// May this request be served? JSON on every hop, the program's included:
/// `{"caller":…,"path":…,"request":…}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "AuthorizerRequest")]
pub struct Request {
    /// Who put it: an account, an agent or a tool, in the form a
    /// [`Creator`] has.
    pub caller: Creator,
    /// The request's path, as the civilization names it: `agents/message`,
    /// `agents/templates/create`, `logs/list`.
    pub path: String,
    /// The request's body, whole, `relay` and every credential in it
    /// included.
    pub request: Value,
}

/// Its JSON, and nothing in front of it. The tag that says which request
/// this is belongs to whichever frame carries it.
impl Encode for Request {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn encode(&self, out: &mut Writer<'_>) -> Result<(), Self::Error> {
        serde_json::to_writer(out, self)
    }
}

impl Decode<'_> for Request {
    /// The ordinary JSON failure.
    type Error = serde_json::Error;

    fn decode(bytes: &[u8]) -> Result<Self, Self::Error> {
        crate::wire::decode::json(bytes)
    }
}
