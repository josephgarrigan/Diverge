//! The agent, made.

use serde::{Deserialize, Serialize};

/// The agent exists: what names it. Its template and its index name it
/// once and for all; its name, while it keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Created {
    /// The name the request gave it; absent when the request gave
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The template it was made from, by id: the one the request named.
    pub template: String,
    /// Its number among every agent the civilization made from that
    /// template.
    pub index: u64,
}
