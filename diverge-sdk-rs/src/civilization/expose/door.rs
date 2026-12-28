//! Which of a tool program's two doors is exposed.

use serde::{Deserialize, Serialize};

/// One of a tool program's two doors. Snake case on the wire:
/// `"frontend"`, `"api"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ExposeDoor")]
#[serde(rename_all = "snake_case")]
pub enum Door {
    /// Its [frontend](crate::shared::containers::frontend), beneath
    /// `/frontend`.
    Frontend,
    /// Its [API](crate::shared::containers::api), beneath `/api`.
    Api,
}
