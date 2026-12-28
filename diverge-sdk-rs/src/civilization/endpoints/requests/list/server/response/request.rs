//! One request, as a list of the requests made of the caller holds it.

use chrono::{DateTime, Utc};
use rmcp::model::ContentBlock;
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;
use crate::civilization::endpoints::requests::RequestId;
use crate::shared::listing::Keyed;

/// One pending request made of the caller.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Request {
    /// What the request is known by: what an answer to it names.
    pub id: RequestId,
    /// The request: its content, in order, as its creator wrote it.
    /// The civilization reads none of it.
    pub request: Vec<ContentBlock>,
    /// Whether the request takes an answer, as its creator said at
    /// its create. `false`: an answer is not taken, and the request
    /// stands until its creator takes it back.
    pub respondable: bool,
    /// Who made the request: an account, by its identity, or an agent
    /// or a tool, as the civilization names a party — see [`Creator`]. Whom
    /// an answer goes to.
    pub from: Creator,
    /// When the request was made. On the wire an RFC 3339 timestamp
    /// in UTC.
    pub created: DateTime<Utc>,
}

/// A request is known by its id.
impl Keyed for Request {
    type Key = RequestId;

    fn key(&self) -> RequestId {
        self.id.clone()
    }
}
