//! Which document, and its type.

use serde_json::Value;

use super::Error;

/// One of the four documents in the root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The civilization's.
    Civilization,
    /// The provider's.
    Provider,
    /// The viewer's.
    Viewer,
    /// The CLI's own.
    Cli,
}

impl Which {
    /// The file's name in the root.
    pub fn file(self) -> &'static str {
        match self {
            Which::Civilization => "civilization.yaml",
            Which::Provider => "provider.yaml",
            Which::Viewer => "viewer.yaml",
            Which::Cli => "cli.yaml",
        }
    }

    /// The document as its program holds it when there is no file:
    /// the type's built-in default, as JSON.
    pub fn default(self) -> Result<Value, Error> {
        let value = match self {
            Which::Civilization => serde_json::to_value(diverge_civilization::config::Config::default()),
            Which::Provider => serde_json::to_value(diverge_provider::config::Config::default()),
            Which::Viewer => serde_json::to_value(crate::config::Viewer::default()),
            Which::Cli => serde_json::to_value(crate::config::Config::default()),
        };
        value.map_err(Error::Json)
    }

    /// The members at the top of the document that its program has
    /// none of and reads past, where every other key it does not
    /// have is refused: the provider's
    /// [`RETIRED`](diverge_provider::config::RETIRED), and none of any
    /// other document's.
    pub fn retired(self) -> &'static [&'static str] {
        match self {
            Which::Provider => &diverge_provider::config::RETIRED,
            Which::Civilization | Which::Viewer | Which::Cli => &[],
        }
    }
}
