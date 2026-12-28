//! The tool on the other side.

use serde::{Deserialize, Serialize};

use crate::civilization::key;
use crate::shared::containers::request::Image;

/// A tool, as the civilization attests it on the `_meta` of what its
/// server answers: the result of a tool call and of a resource read,
/// each tool of a tools list, each resource of a resources list, each
/// notification. One object, its `kind` the string `tool`:
/// `{"kind":"tool","image":…,"template":…,"owner":…}`.
///
/// A tool is its template and its owner, and the image its container
/// was made from: the image and the template are the run request's,
/// and the owner the agent the tool is for, or nobody in particular:
/// see [`key::Owner`].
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
