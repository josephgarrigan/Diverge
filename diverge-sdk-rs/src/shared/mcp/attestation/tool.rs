//! The tool on the other side.

use serde::{Deserialize, Serialize};

use crate::daemon::key;
use crate::shared::containers::request::Image;

/// A tool, as the daemon attests it on the `_meta` of everything its
/// server answers: the result of each of the four exchanges, each
/// tool of a tools list, each resource of a resources list, each
/// notification. One object, its `kind` the string `tool`:
/// `{"kind":"tool","image":…,"template":…,"owner":…}`.
///
/// A tool is its template and its owner, and the image its container
/// was made from. The rules:
///
/// 1. **A tool this daemon runs**: the image and the template are the
///    run request's, and the owner the agent the tool is for, or
///    nobody in particular: see [`key::Owner`].
/// 2. **A tool another daemon runs**, which an agent here lists: the
///    owner is that daemon, as the agent's record names it, and the
///    image and the template are what that daemon told in the
///    `Connected` answer that opened the
///    [`connect`](crate::daemon::endpoints::tools::connect), once, as
///    the scope opened — this daemon's stamp, not that daemon's, which
///    is replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "kind", rename = "tool")]
pub struct Tool {
    /// The image it was made from.
    pub image: Image,
    /// The tool template it was made from, by id.
    pub template: String,
    /// Whose it is: see [`key::Owner`].
    pub owner: key::Owner,
}

impl Tool {
    /// The image the tool's container was made from.
    pub fn image(&self) -> &Image {
        &self.image
    }
}
