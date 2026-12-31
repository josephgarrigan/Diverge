//! A tool's image's document.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Mode, Scope};
use crate::shared::description::Description;

/// The document of an image whose program is a tool: its `type` is
/// `tool`. A tool is made from the image by a tool template of it —
/// see [`tools`](crate::civilization::endpoints::tools) — and
/// an agent comes to have one in one of two ways, which the image does
/// not choose between:
///
/// 1. **By its template**, which lists the tool template: for as long as
///    the agent is.
/// 2. **Attached**: a caller attaches it to the agent, and may detach it.
///
/// The image's [`Mode`] and its [`Scope`] are read either way: how the
/// tool is kept running, and how far it is shared. It has no `chat`
/// and no `structured_decisions`, which are an
/// agent's: a frontmatter that states either, whatever its value, is
/// not this document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "DocumentTool")]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The image's own name, as its author states it: what a
    /// repository may be named, but that it may have capitals, which
    /// [`named`](super::named) states and
    /// [`Document::parse`](super::Document::parse) holds it to.
    /// Nothing makes it unique: two images may say the same name, and
    /// the digest is still what an image is.
    pub name: String,
    /// What the image is, in one line, as its author states it: a
    /// [`Description`], and so at most
    /// [`DESCRIPTION_CHARACTERS`](crate::shared::description::DESCRIPTION_CHARACTERS)
    /// characters of plain text. The one description an image has: it
    /// is the image's own, read out of it wherever the image is, and
    /// no party keeps another beside the image.
    pub description: Description,
    /// The JSON Schema of the image's
    /// [`arguments`](crate::shared::containers::request::Container::arguments),
    /// as the frontmatter states it: a JSON object, since a schema is
    /// one and [`Document::parse`](super::Document::parse) refuses
    /// anything else. A [`Value`] rather than a typed schema, because
    /// a schema is a document in its own vocabulary and this crate has
    /// no business restating it.
    pub schema: Value,
    /// The memory the image's program needs, in BYTES: see
    /// [`Agent::memory`](super::Agent::memory), which this is, member
    /// for member.
    pub memory: u64,
    /// The bytes the image's program needs to write, in BYTES: see
    /// [`Agent::disk`](super::Agent::disk), which this is, member for
    /// member.
    pub disk: u64,
    /// How every tool made from the image is kept running: lazy or
    /// eager. See [`Mode`]. Required.
    pub mode: Mode,
    /// How far a tool made from the image is shared: one
    /// per agent, or one for all. See [`Scope`]. Required.
    pub scope: Scope,
    /// Whether the program serves a frontend beneath `/frontend` (see
    /// [`frontend`](crate::shared::containers::frontend)): `true` only
    /// where the frontmatter says so. Absent, `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub frontend: bool,
    /// Whether the program serves an API beneath `/api` (see
    /// [`api`](crate::shared::containers::api)): `true` only where the
    /// frontmatter says so. Absent, `false`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub api: bool,
    /// Whether the program answers, on `POST /authorizer`, whether a
    /// request may be served (see
    /// [`authorizer`](crate::shared::containers::authorizer)): `true` only
    /// where the frontmatter says so. Absent, `false`, and no account and
    /// no template can name a tool of the image its authorizer.
    #[serde(default, skip_serializing_if = "is_false")]
    pub authorizer: bool,
    /// Everything after the closing `---` line, verbatim: leading
    /// blank lines, trailing newline and all.
    pub body: String,
}

/// Whether a flag is unset, which a frontmatter leaves out.
fn is_false(flag: &bool) -> bool {
    !*flag
}
