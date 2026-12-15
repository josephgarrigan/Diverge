//! Every tool, the tools the agent that asks has, the tool itself,
//! the tools listed, or only these.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::de::Deserializer;
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use super::{Key, Listed};
use crate::shared::permission::Tags;

/// How far a grant over tools reaches: every one there is, the
/// tools the agent holding the grant has, the one tool that holds the
/// grant, the tools
/// listed, or only those the [`Tags`] let through. Flat on the wire:
/// the string `"any"`, the string `"attached"`, the string `"self"`,
/// the object `{"tools":[…]}`, or the tags object as it is. No word
/// is an object, and neither object decodes as the other, so the five
/// shapes never collide; a string that is none of the words does not
/// decode.
///
/// # `self` is the tool that holds the grant
///
/// The word names nothing and reaches exactly one record: the
/// tool whose container declared the grant. Held by a
/// tool's container, it reaches that tool and no other,
/// whatever its tags or the agents that have it, judged at every
/// request. Held by an agent's container it reaches nothing: an agent
/// is no tool. It is not `attached`, which reaches the other side and
/// never the container that holds the grant. It is a reach as any is,
/// of an
/// [`Over`](super::Over) grant and of a tagging grant alike. See
/// [`agents::Within`](crate::shared::permission::agents::Within) for
/// the same word of an agent.
///
/// # `attached` is the tools the agent has
///
/// The word names nothing and reaches the tools on the other side
/// from the container that holds the grant, judged
/// at every request, whether or not any of them runs. The rules:
///
/// 1. **Held by an agent's container**, it reaches the tools the agent
///    has: those whose templates its latest registration declared and
///    those its record lists — the tools of its own, the shared ones,
///    and another daemon's among them.
/// 2. **Held by a tool's container**, it reaches nothing: agents have
///    tools, and no tool has a tool.
///
/// See
/// [`agents::Within`](crate::shared::permission::agents::Within) for
/// the same word the other way.
///
/// # `{"tools":[…]}` is exactly the tools listed
///
/// Each a [`Key`], as the kind's [`Listed`] states: it reaches those
/// and no other, whatever their tags or the agents that have them,
/// judged at
/// every request; one that does not exist, or no longer does, is
/// reached by nothing. An empty list reaches nothing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Within {
    /// Every one: the string `"any"`.
    Any,
    /// The tools the agent has: the string `"attached"`.
    Attached,
    /// The tool that holds the grant: the string `"self"`.
    Itself,
    /// Exactly the tools listed: the object `{"tools":[…]}`.
    Tools(Vec<Key>),
    /// Only the tools the tags let through, as a test.
    Only(Tags),
}

/// The listed form borrowed, to be written without a copy.
#[derive(Serialize)]
struct ListedRef<'a> {
    tools: &'a [Key],
}

impl Serialize for Within {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Within::Any => serializer.serialize_str("any"),
            Within::Attached => serializer.serialize_str("attached"),
            Within::Itself => serializer.serialize_str("self"),
            Within::Tools(tools) => ListedRef { tools }.serialize(serializer),
            Within::Only(only) => only.serialize(serializer),
        }
    }
}

/// The three words, so that each is read as a word and not as tags.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Word {
    Any,
    Attached,
    #[serde(rename = "self")]
    Itself,
}

/// The three shapes, tried in order: a word, then the list — the
/// kind's own [`Listed`] — then the tags. The list requires its one
/// member and the tags refuse it, so an object is one or the other and
/// never both.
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
            Repr::Listed(listed) => Within::Tools(listed.tools),
            Repr::Only(only) => Within::Only(only),
        })
    }
}

/// The five shapes as a schema: one of the words, the list, or the
/// tags' own. Written by hand because the derive follows a derived
/// serde and this type's serde is its own.
impl JsonSchema for Within {
    fn schema_name() -> Cow<'static, str> {
        "ToolsWithin".into()
    }

    fn schema_id() -> Cow<'static, str> {
        "diverge_sdk::shared::permission::tools::Within".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let listed = generator.subschema_for::<Listed>();
        let only = generator.subschema_for::<Tags>();
        json_schema!({
            "anyOf": [
                { "type": "string", "const": "any" },
                { "type": "string", "const": "attached" },
                { "type": "string", "const": "self" },
                listed,
                only
            ]
        })
    }
}
