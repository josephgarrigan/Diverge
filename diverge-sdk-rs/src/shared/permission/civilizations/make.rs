//! What brings a remote civilization's record into being.

use serde::{Deserialize, Serialize};

/// The actions over remote civilizations that make one where there was none,
/// which a grant holds or does not and judges by nothing else. Snake case
/// on the wire: `"add"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Make {
    /// Record a remote civilization, as
    /// [`civilizations::add`](crate::civilization::endpoints::civilizations::add) does.
    Add,
}
