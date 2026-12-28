//! The document.

use diverge_sdk::civilization::DEFAULT_PORT;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::Civilization;

/// The name the built-in default civilization has.
pub const LOCAL: &str = "local";

/// The whole of `cli.yaml`: the civilizations, by name, and which is dialled
/// when the command line names none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Config {
    /// The civilization dialled when the command line names none, by its
    /// name in `civilizations`.
    pub default: String,
    /// The civilizations the CLI may dial, by name, in the order the document
    /// gives them.
    pub civilizations: IndexMap<String, Civilization>,
}

impl Default for Config {
    /// The built-in default: one civilization, [`LOCAL`], on this host at
    /// the civilization's own default port, with no account: a civilization admits
    /// no one it holds no account for, and the CLI holds none until the
    /// document names one.
    fn default() -> Self {
        let local = Civilization {
            address: format!("ws://127.0.0.1:{DEFAULT_PORT}/"),
            default: None,
            identity: None,
            accounts: IndexMap::new(),
        };
        Config {
            default: LOCAL.to_string(),
            civilizations: IndexMap::from([(LOCAL.to_string(), local)]),
        }
    }
}
