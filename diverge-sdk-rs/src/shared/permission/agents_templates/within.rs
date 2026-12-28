//! Every agent template, the templates of the agents that have the
//! tool that asks, the templates listed, or only these.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::Deserializer;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use super::Listed;
use crate::shared::permission::Tags;

/// How far a grant over agent templates reaches: every agent template
/// there is, the templates of the agents that have the tool holding
/// the grant, the templates listed, or only those the [`Tags`] let
/// through. Flat on the wire: the string `"any"`, the string
/// `"attached"`, the object `{"ids":[…]}`, or the tags object as it
/// is. No word is an object, and neither object decodes as the other,
/// so the four shapes never collide; a string that is neither word
/// does not decode.
///
/// # `attached` is the templates of the agents that have the tool
///
/// A word no grant of the civilization's own has: it names nothing and
/// reaches the agent templates on the other side from the container
/// that holds the grant. The rules:
///
/// 1. **The template of every agent that has the tool.** Held by a
///    tool's container, it reaches the template each agent that has
///    the tool was made from, whether or not that agent is active,
///    judged at every request. The agents that have a tool are those
///    [`agents::Within`](crate::shared::permission::agents::Within)
///    states: those whose latest registration declared its template,
///    and those whose record lists it.
/// 2. **Held by an agent's container**, it reaches nothing: agents
///    have tools, and no agent has an agent. The tool templates have
///    the same word the other way: see
///    [`tools_templates::Within`](crate::shared::permission::tools_templates::Within).
/// 3. **Every action, and tagging.** It is a reach as any is: of an
///    [`Over`](super::Over) grant and of a tagging grant alike.
/// 4. **No template of its own.** A container's own template is not
///    reached by the word, and there is no `self` over templates.
///
/// # `{"ids":[…]}` is exactly the templates listed
///
/// The kind's own [`Listed`]: each a template by its id. It reaches
/// those templates and no other, whatever their tags; one that does
/// not exist, or no longer does, is reached by nothing. An empty list
/// reaches nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Within {
    /// Every agent template: the string `"any"`.
    Any,
    /// The templates of the agents that have the tool: the string
    /// `"attached"`.
    Attached,
    /// Exactly the templates listed: the object `{"ids":[…]}`.
    Listed(Listed),
    /// Only the templates the tags let through, as a test.
    Only(Tags),
}

impl Default for Within {
    fn default() -> Self {
        Within::Any
    }
}

impl Serialize for Within {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Within::Any => serializer.serialize_str("any"),
            Within::Attached => serializer.serialize_str("attached"),
            Within::Listed(listed) => listed.serialize(serializer),
            Within::Only(only) => only.serialize(serializer),
        }
    }
}

/// The two words, so that each is read as a word and not as tags.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Word {
    Any,
    Attached,
}

/// The three shapes, tried in order: a word, then the list — the
/// kind's own [`Listed`] — then the tags. The list requires its one
/// member and the tags refuse it, so an object is one or the other
/// and never both.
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
            Repr::Listed(listed) => Within::Listed(listed),
            Repr::Only(only) => Within::Only(only),
        })
    }
}

/// The four shapes as a schema: one of the words, the list, or the
/// tags' own. Written by hand because the derive follows a derived
/// serde and this type's serde is its own.
impl JsonSchema for Within {
    fn schema_name() -> Cow<'static, str> {
        "AgentsTemplatesWithin".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "diverge_sdk::shared::permission::agents_templates::Within".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let listed = generator.subschema_for::<Listed>();
        let only = generator.subschema_for::<Tags>();
        json_schema!({
            "anyOf": [
                { "type": "string", "const": "any" },
                { "type": "string", "const": "attached" },
                listed,
                only
            ]
        })
    }
}
