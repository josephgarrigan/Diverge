//! The image's document, parsed and written.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Agent, Chat, FalseOr, Mode, ParseError, Scope, StructuredDecisions, Tool, named};
use crate::shared::description::Description;

/// `/.diverge/DIVERGE.md`, parsed: an agent's image's document or a
/// tool's, told apart by the member `type`, which is `agent` or
/// `tool`.
///
/// The frontmatter is one JSON object — raw JSON, which is YAML's flow
/// style and so reads as a frontmatter anywhere one is expected. Its
/// member `type` says which of the two it is, and what else it may
/// hold follows from that. Both have `name`, `description`,
/// `schema`, `memory`, `disk` and `mode`. An agent's has
/// `chat` and `structured_decisions` besides, at least one of them an
/// object. A tool's has `scope` besides, and
/// `frontend` where its program serves one, `api` where its
/// program serves one, and `authorizer` where its program answers as
/// one; an agent's has none of the four. No frontmatter has a
/// member that is none of its type's. The body is the image's prose — what it runs,
/// kept as the author left it — and is the long account of the image,
/// as `description` is the short one.
///
/// An image is one of the two and never both. How an agent comes to
/// have a tool of a tool's image is not the image's to say: its
/// template lists a tool template of the image, or one is attached to
/// it. See [`Tool`].
///
/// The two are different documents and not one with members left
/// out: an image is asked for its document by its digest, by a caller
/// that does not know which of the two it is, and the answer says.
/// The provider carries and does not read any of it; a caller reads
/// the type to know what the image is, the name to call it something,
/// the description to say what it is, the schema to learn what its
/// program takes, and the rest to learn what a container of it needs
/// and how it is kept, without knowing the image.
///
/// On the wire, and as JSON anywhere, a document is one object: the
/// member `type`, then its variant's own members.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Document {
    /// An agent's image's: `"type": "agent"`. See [`Agent`].
    Agent(Agent),
    /// A tool's image's: `"type": "tool"`. See [`Tool`].
    Tool(Tool),
}

/// An agent's frontmatter as written, less its `type`: these members
/// and no other.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentFrontmatter {
    name: String,
    description: Description,
    schema: Value,
    memory: u64,
    disk: u64,
    #[serde(default, skip_serializing_if = "FalseOr::is_false")]
    chat: FalseOr<Chat>,
    #[serde(default, skip_serializing_if = "FalseOr::is_false")]
    structured_decisions: FalseOr<StructuredDecisions>,
    /// Required: absent is refused, or read as `lazy` where the parse
    /// is backwards compatible. See [`Document::parse`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mode: Option<Mode>,
}

/// A tool's frontmatter as written, less its `type`: these members
/// and no other.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolFrontmatter {
    name: String,
    description: Description,
    schema: Value,
    memory: u64,
    disk: u64,
    mode: Mode,
    scope: Scope,
    #[serde(default, skip_serializing_if = "is_false")]
    frontend: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    api: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    authorizer: bool,
}

/// A frontmatter as it is written out: `type` first, then its
/// variant's members.
#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Frontmatter {
    Agent(AgentFrontmatter),
    Tool(ToolFrontmatter),
}

/// Whether a flag is unset, which a frontmatter leaves out.
fn is_false(flag: &bool) -> bool {
    !*flag
}

/// Whether one line, as [`str::split_inclusive`] on `\n` yields it, is
/// a fence: exactly `---`, with or without the newline that ends it.
fn is_fence(line: &str) -> bool {
    line.strip_suffix('\n').unwrap_or(line) == "---"
}

/// Rules 6 and 7 of [`Document::parse`]: `name` is an image's name,
/// and `schema` is an object.
fn held(name: &str, schema: &Value) -> Result<(), ParseError> {
    if !named(name) {
        return Err(ParseError::Name);
    }
    if !schema.is_object() {
        return Err(ParseError::NotObject);
    }
    Ok(())
}

impl Document {
    /// Read a `/.diverge/DIVERGE.md` from its text.
    ///
    /// `backwards_compatible` reads a document by the rules as they
    /// were when it may have been written, rather than as they are:
    /// it is for a party that holds documents written before a rule
    /// was made stricter — a registry, serving the images it already
    /// holds — and is `false` for every party that takes a document
    /// in now. Every rule a release makes stricter is relaxed by it,
    /// and only by it, as rule 5 states of an agent's `mode`.
    ///
    /// The rules, in the order they are checked:
    ///
    /// 1. The text begins with a line that is exactly `---`. A line
    ///    ends at `\n`, so a fence followed by anything else — a
    ///    space, a carriage return — is not one. Otherwise
    ///    [`ParseError::NoFrontmatter`].
    /// 2. The frontmatter is every line after it up to the next line
    ///    that is exactly `---`, which closes it. No such line is
    ///    [`ParseError::Unterminated`].
    /// 3. The frontmatter parses as JSON into one object. Otherwise
    ///    [`ParseError::Json`].
    /// 4. The object has the member `type`, and its value is the
    ///    string `agent` or the string `tool`. A `type` that is
    ///    absent, that is no string, or that is any other string —
    ///    `standalone_tool` and `dependency_tool` among them — is
    ///    [`ParseError::Type`].
    /// 5. The object's other members are exactly its type's.
    ///    - Both types have `name`, a string; `description`, a
    ///      string that is a [`Description`] — one line, trimmed, of
    ///      one to
    ///      [`DESCRIPTION_CHARACTERS`](crate::shared::description::DESCRIPTION_CHARACTERS)
    ///      characters; `schema`; `memory` and `disk`, each a whole
    ///      number of bytes from 0 to 2 to the power 64 less 1; and
    ///      `mode`, the string `lazy` or the string `eager`; all six
    ///      required — but that, read `backwards_compatible`, an
    ///      agent's `mode` absent is `lazy`, as every agent was before
    ///      an agent's document stated one.
    ///    - An agent's has, besides, perhaps `chat` and perhaps
    ///      `structured_decisions`, each `false` or an object as
    ///      [`FalseOr`] reads one, `false` when absent.
    ///    - A tool's has, besides, `scope`, the string `instance` or
    ///      the string `template`, required; and perhaps `frontend`,
    ///      perhaps `api` and perhaps `authorizer`, each a boolean,
    ///      `false` when absent.
    ///
    ///    A member of the other type's is a member that is none of
    ///    this type's, whatever its value: `chat` or
    ///    `structured_decisions` in a tool's, `scope`, `frontend`,
    ///    `api` or `authorizer` in an agent's. A member missing — a
    ///    tool's `scope` among them — a member that is none
    ///    of its type's, a member of the wrong type, or a
    ///    `description` that is no [`Description`], is
    ///    [`ParseError::Json`].
    /// 6. `name` is an image's name, as [`named`] states one: 1 to
    ///    [`NAME_BYTES`](super::NAME_BYTES) bytes, of runs of `a` to
    ///    `z`, `A` to `Z` and `0` to `9` joined by `.`, `_`, `__` or
    ///    one or more `-`, neither beginning nor ending with one of
    ///    those. It is the rule of a registry's repository name, but
    ///    that a repository's has no capital:
    ///    [`named_lowercase`](super::named_lowercase). Otherwise
    ///    [`ParseError::Name`].
    /// 7. `schema` is an object, since a JSON Schema is one; any other
    ///    value is [`ParseError::NotObject`].
    /// 8. In an agent's, at least one of `chat` and
    ///    `structured_decisions` is an object. Both `false`, both
    ///    absent, or one `false` and the other absent, is
    ///    [`ParseError::Neither`].
    /// 9. The body is everything after the closing line, as the
    ///    author left it: nothing is trimmed, and a document whose
    ///    closing line is its last has an empty body.
    ///
    /// The text's size is not among them: whoever reads the file out
    /// of an image holds it to [`MAX_BYTES`](super::MAX_BYTES) before
    /// this is called.
    pub fn parse(text: &str, backwards_compatible: bool) -> Result<Document, ParseError> {
        let mut lines = text.split_inclusive('\n');
        let opening = lines.next().ok_or(ParseError::NoFrontmatter)?;
        if !is_fence(opening) {
            return Err(ParseError::NoFrontmatter);
        }
        let start = opening.len();
        let mut end = start;
        loop {
            let line = lines.next().ok_or(ParseError::Unterminated)?;
            if is_fence(line) {
                let body = text[end + line.len()..].to_owned();
                return Document::of(&text[start..end], body, backwards_compatible);
            }
            end += line.len();
        }
    }

    /// Rules 3 to 8 of [`parse`](Self::parse), over the frontmatter's
    /// text, with the body it closes over.
    fn of(frontmatter: &str, body: String, backwards_compatible: bool) -> Result<Document, ParseError> {
        // Rule 3.
        let mut members: Map<String, Value> = serde_json::from_str(frontmatter).map_err(ParseError::Json)?;
        // Rule 4.
        let kind = match members.remove("type") {
            Some(Value::String(kind)) => kind,
            _ => return Err(ParseError::Type),
        };
        let members = Value::Object(members);
        // Rules 5 to 8.
        Ok(match kind.as_str() {
            "agent" => {
                let AgentFrontmatter { name, description, schema, memory, disk, chat, structured_decisions, mode } =
                    serde_json::from_value(members).map_err(ParseError::Json)?;
                let mode = match (mode, backwards_compatible) {
                    (Some(mode), _) => mode,
                    (None, true) => Mode::Lazy,
                    (None, false) => return Err(ParseError::Json(serde::de::Error::missing_field("mode"))),
                };
                held(&name, &schema)?;
                if chat.is_false() && structured_decisions.is_false() {
                    return Err(ParseError::Neither);
                }
                Document::Agent(Agent { name, description, schema, memory, disk, chat, structured_decisions, mode, body })
            }
            "tool" => {
                let ToolFrontmatter { name, description, schema, memory, disk, mode, scope, frontend, api, authorizer } =
                    serde_json::from_value(members).map_err(ParseError::Json)?;
                held(&name, &schema)?;
                Document::Tool(Tool { name, description, schema, memory, disk, mode, scope, frontend, api, authorizer, body })
            }
            _ => return Err(ParseError::Type),
        })
    }

    /// Write the document back as its text: `---`, the frontmatter —
    /// `type` first, then the name, the description, the schema, the
    /// memory, the disk, in a tool's the
    /// `mode` and the `scope`, and its `frontend`,
    /// `api` and `authorizer`, each when it is
    /// `true`, and, in an agent's, `chat` and `structured_decisions`
    /// when they are not `false`, and then the `mode` — pretty-printed, `---`, and the
    /// body, each fence on a line of its own. One shape is written and
    /// read: the assembler that makes an image's file and any later
    /// writer use this, and [`parse`](Self::parse) of what it writes
    /// is this document again, member for member, for any document
    /// [`parse`](Self::parse) yields: a pretty-printed object has no
    /// line that is exactly `---`, and the body is copied verbatim.
    ///
    /// The `Result` is serde's: serializing a string and a [`Value`]
    /// does not fail, and the signature carries what the serializer
    /// says rather than asserting it.
    pub fn render(&self) -> Result<String, serde_json::Error> {
        let frontmatter = match self {
            Document::Agent(agent) => Frontmatter::Agent(AgentFrontmatter {
                name: agent.name.clone(),
                description: agent.description.clone(),
                schema: agent.schema.clone(),
                memory: agent.memory,
                disk: agent.disk,
                chat: agent.chat,
                structured_decisions: agent.structured_decisions,
                mode: Some(agent.mode),
            }),
            Document::Tool(tool) => Frontmatter::Tool(ToolFrontmatter {
                name: tool.name.clone(),
                description: tool.description.clone(),
                schema: tool.schema.clone(),
                memory: tool.memory,
                disk: tool.disk,
                mode: tool.mode,
                scope: tool.scope,
                frontend: tool.frontend,
                api: tool.api,
                authorizer: tool.authorizer,
            }),
        };
        let frontmatter = serde_json::to_string_pretty(&frontmatter)?;
        Ok(format!("---\n{frontmatter}\n---\n{}", self.body()))
    }

    /// The image's own name, whichever type it is.
    pub fn name(&self) -> &str {
        match self {
            Document::Agent(agent) => &agent.name,
            Document::Tool(tool) => &tool.name,
        }
    }

    /// What the image is, in one line, whichever type it is.
    pub fn description(&self) -> &Description {
        match self {
            Document::Agent(agent) => &agent.description,
            Document::Tool(tool) => &tool.description,
        }
    }

    /// The JSON Schema of the image's arguments, whichever type it is.
    pub fn schema(&self) -> &Value {
        match self {
            Document::Agent(agent) => &agent.schema,
            Document::Tool(tool) => &tool.schema,
        }
    }

    /// The memory the image's program needs, in bytes, whichever type
    /// it is.
    pub fn memory(&self) -> u64 {
        match self {
            Document::Agent(agent) => agent.memory,
            Document::Tool(tool) => tool.memory,
        }
    }

    /// The bytes the image's program needs to write, whichever type it
    /// is.
    pub fn disk(&self) -> u64 {
        match self {
            Document::Agent(agent) => agent.disk,
            Document::Tool(tool) => tool.disk,
        }
    }

    /// How an agent or a tool made from the image is kept running,
    /// whichever type it is.
    pub fn mode(&self) -> Mode {
        match self {
            Document::Agent(agent) => agent.mode,
            Document::Tool(tool) => tool.mode,
        }
    }

    /// How far a tool made from the image is shared, where
    /// the image is a tool's; `None` for an agent's.
    pub fn scope(&self) -> Option<Scope> {
        match self {
            Document::Agent(_) => None,
            Document::Tool(tool) => Some(tool.scope),
        }
    }

    /// Whether the program serves a frontend: a tool's says; an
    /// agent's never does.
    pub fn frontend(&self) -> bool {
        match self {
            Document::Agent(_) => false,
            Document::Tool(tool) => tool.frontend,
        }
    }

    /// Whether the program serves an API: a tool's says; an agent's
    /// never does.
    pub fn api(&self) -> bool {
        match self {
            Document::Agent(_) => false,
            Document::Tool(tool) => tool.api,
        }
    }

    /// Whether the program answers whether a request is authorized: a
    /// tool's says; an agent's never does.
    pub fn authorizer(&self) -> bool {
        match self {
            Document::Agent(_) => false,
            Document::Tool(tool) => tool.authorizer,
        }
    }

    /// The prose beneath the frontmatter, whichever type it is.
    pub fn body(&self) -> &str {
        match self {
            Document::Agent(agent) => &agent.body,
            Document::Tool(tool) => &tool.body,
        }
    }

    /// The agent's document, where this is one; `None` for a tool's.
    pub fn agent(&self) -> Option<&Agent> {
        match self {
            Document::Agent(agent) => Some(agent),
            Document::Tool(_) => None,
        }
    }

    /// The tool's document, where this is one; `None` for an agent's.
    pub fn tool(&self) -> Option<&Tool> {
        match self {
            Document::Tool(tool) => Some(tool),
            Document::Agent(_) => None,
        }
    }
}
