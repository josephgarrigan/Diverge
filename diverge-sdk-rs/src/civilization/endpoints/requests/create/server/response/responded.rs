//! The request's answer.

use rmcp::model::ContentBlock;
use serde::{Deserialize, Serialize};

use crate::civilization::creator::Creator;

/// The one answer the request got.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Responded {
    /// The answer: its content, in order, as the party that answered
    /// wrote it.
    /// The civilization reads none of it.
    pub response: Vec<ContentBlock>,
    /// Who answered: an account, by its identity, or an agent or a
    /// tool, as the civilization names a party — see [`Creator`]. One of those the
    /// request was made of.
    pub from: Creator,
}
