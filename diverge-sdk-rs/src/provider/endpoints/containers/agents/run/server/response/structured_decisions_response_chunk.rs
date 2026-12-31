//! The structured decisions response chunk.

use indexmap::IndexMap;
use rmcp::model::MetaObject;
use serde::{Deserialize, Serialize};

use crate::shared::containers::structured_decisions::Answer;

/// The agent's answers to a structured decision: one
/// [`Answer`] for each question, keyed by the question's id, each of
/// the kind its question is. Whole, never a delta: a decision is
/// answered at once.
///
/// Its `key` is the decision's it answers, as the decision carried it:
/// what ties the two, since a run a decision started takes more
/// decisions, and the program answers them in any order. It is said
/// before that run ends, and in no later one. With no
/// `key`, or one no unanswered decision of its run carried, it answers
/// none, and
/// the civilization's log keeps it as answers no decision asked for: see
/// [`agent_log`](crate::civilization::agent_log).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct StructuredDecisionsResponseChunk {
    pub r#type: StructuredDecisionsResponseChunkType,
    /// The key of the decision answered. Absent, it answers none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Each question's answer, by the question's id.
    pub decisions: IndexMap<String, Answer>,
    #[serde(rename = "_meta", default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<MetaObject>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[derive(schemars::JsonSchema)]
pub enum StructuredDecisionsResponseChunkType {
    #[serde(rename = "structured_decisions_response")]
    #[default]
    StructuredDecisionsResponse,
}
