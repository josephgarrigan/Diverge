//! Every agent, the agents that have the tool that asks, the agent
//! itself, those never active, the agents listed, or only these.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::Deserializer;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use super::{Key, Listed};
use crate::shared::permission::Tags;

/// How far a grant over agents reaches: every agent there is, the
/// agents that have the tool holding the grant, the agents that have
/// never been active, the agents listed, or only those the [`Tags`]
/// let through; or the one agent that holds the grant. Flat on the
/// wire: the string `"any"`, the string `"attached"`, the string
/// `"self"`, the string `"never_active"`, the object
/// `{"agents":[…]}`, or the tags object as it is. No word is an
/// object, and neither object decodes as the other, so the six shapes
/// never collide; a string that is none of the words does not decode.
///
/// # `self` is the agent that holds the grant
///
/// The word names nothing and reaches exactly one record: the agent
/// whose container declared the grant. The rules:
///
/// 1. **Held by an agent's container**, it reaches that agent and no
///    other, whatever its tags, its tools or its activity,
///    judged at every request.
/// 2. **Held by a tool's container**, it reaches nothing: a tool is no
///    agent. Tools have the same word for a tool's own record: see
///    [`tools::Within`](crate::shared::permission::tools::Within).
/// 3. **Not `attached`.** `attached` reaches the other side, and
///    never the container that holds the grant.
/// 4. **Every action, and tagging.** It is a reach as any is: of an
///    [`Over`](super::Over) grant and of a tagging grant alike.
///
/// # `attached` is the agents that have the tool
///
/// A word no grant of the civilization's own has: it names nothing and
/// reaches the records on the other side from the container that
/// holds the grant. Over agents, that is the agents that have the
/// tool that holds the grant, judged at every request, whether or not
/// any of them is active. An agent has a tool where its latest
/// registration declared the tool's template, or its record lists
/// it: for a tool of the `instance` scope that is the one agent it is
/// for, and for a tool of the `template` scope every agent that has
/// it. A tool that
/// may `message` within `attached` may message its own agents and no
/// other, whatever their tags, which is what a tool that answers to
/// its agents asks for. Held by an agent's container it reaches
/// nothing: agents have tools, and no agent has an agent. Tools have
/// the same word the other way: see
/// [`tools::Within`](crate::shared::permission::tools::Within).
///
/// # `never_active` is the agents that have never run
///
/// Every agent no container has ever been started for — no
/// `last_active` — judged per agent at every request, so an agent
/// leaves this reach the moment it first runs, and is reached after
/// only if another grant reaches it (`attached`, once it has the
/// tool). What a tool asks for that must reach agents before
/// any of them has it: to look one up, list them, or
/// send one its first message. The civilization judges it as its own grant
/// over agents whose filter is `{"active": "never"}`.
///
/// # `{"agents":[…]}` is exactly the agents listed
///
/// The one form that names anything, and it names agents only: each a
/// [`Key`], the template and index that are one agent's on the civilization
/// holding it. It reaches those agents and no other, whatever their
/// tags, their tools or their activity, judged at every request;
/// one that does not exist, or no longer does, is reached by nothing.
/// What a tool asks for whose arguments are themselves a list of
/// agents — the program declares, at its registration, the agents its
/// arguments gave it, and is held to them. The list is one civilization's:
/// an index is counted by the civilization that made the agent, so a
/// declaration that lists agents is computed from the arguments at
/// every registration and is never a constant of the image. An empty
/// list reaches nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Within {
    /// Every agent: the string `"any"`.
    Any,
    /// The agents that have the tool: the string `"attached"`.
    Attached,
    /// The agent that holds the grant: the string `"self"`.
    Itself,
    /// The agents that have never been active: the string
    /// `"never_active"`.
    NeverActive,
    /// Exactly the agents listed: the object `{"agents":[…]}`.
    Agents(Vec<Key>),
    /// Only the agents the tags let through, as a test.
    Only(Tags),
}

/// The listed form borrowed, to be written without a copy.
#[derive(Serialize)]
struct ListedRef<'a> {
    agents: &'a [Key],
}

impl Serialize for Within {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Within::Any => serializer.serialize_str("any"),
            Within::Attached => serializer.serialize_str("attached"),
            Within::Itself => serializer.serialize_str("self"),
            Within::NeverActive => serializer.serialize_str("never_active"),
            Within::Agents(agents) => ListedRef { agents }.serialize(serializer),
            Within::Only(only) => only.serialize(serializer),
        }
    }
}

/// The four words, so that each is read as a word and not as tags.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Word {
    Any,
    Attached,
    #[serde(rename = "self")]
    Itself,
    NeverActive,
}

/// The three shapes, tried in order: a word, then the list — the
/// kind's own [`Listed`] — then the tags. The list requires its one member and the tags refuse it, so
/// an object is one or the other and never both.
#[derive(Deserialize)]
#[serde(untagged)]
enum Repr {
    Word(Word),
    Listed(Listed),
    Only(Tags),
}

impl<'de> Deserialize<'de> for Within {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Repr::deserialize(deserializer)? {
            Repr::Word(Word::Any) => Within::Any,
            Repr::Word(Word::Attached) => Within::Attached,
            Repr::Word(Word::Itself) => Within::Itself,
            Repr::Word(Word::NeverActive) => Within::NeverActive,
            Repr::Listed(listed) => Within::Agents(listed.agents),
            Repr::Only(only) => Within::Only(only),
        })
    }
}

/// The six shapes as a schema: one of the words, the list, or the
/// tags' own. Written by hand because the derive follows a derived
/// serde and this type's serde is its own.
impl JsonSchema for Within {
    fn schema_name() -> Cow<'static, str> {
        "AgentsWithin".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "diverge_sdk::shared::permission::agents::Within".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let listed = generator.subschema_for::<Listed>();
        let only = generator.subschema_for::<Tags>();
        json_schema!({
            "anyOf": [
                { "type": "string", "const": "any" },
                { "type": "string", "const": "attached" },
                { "type": "string", "const": "self" },
                { "type": "string", "const": "never_active" },
                listed,
                only
            ]
        })
    }
}
