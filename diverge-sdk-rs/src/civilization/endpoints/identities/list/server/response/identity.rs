//! One identity, as a list answers it.

use serde::{Deserialize, Serialize};

/// One identity the civilization has, or knows of and is missing: its issuer, its subject,
/// the tags the civilization keeps on it, and where it is kept. No token is
/// ever answered.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
pub struct Identity {
    /// The issuer, exactly as its tokens' `iss` names it.
    pub issuer: String,
    /// The subject: its tokens' `sub`.
    pub subject: String,
    /// The tags on it, as [`tag`](crate::civilization::endpoints::identities::tag)
    /// put them, sorted; none where it has none.
    pub tags: Vec<String>,
    /// Where it is kept.
    pub source: Source,
}

/// Where an identity is kept. Snake case on the wire: `"postgres"`,
/// `"filesystem"`, `"missing"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// In the civilization's database.
    Postgres,
    /// In a file on the civilization's host, and not in its database.
    Filesystem,
    /// In neither: the civilization knows of the identity by the tags on it,
    /// or by a record of a remote civilization that names it as our account
    /// there. It is signed in again, or deleted.
    Missing,
}
