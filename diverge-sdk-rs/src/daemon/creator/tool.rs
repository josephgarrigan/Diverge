//! A tool as a creator.

use serde::{Deserialize, Serialize};

use crate::daemon::key;

/// A tool of the client's that made something, named once and for all
/// by the template it was made from and whose it is: see
/// [`key::Tool`]. Another daemon's tool makes nothing here, so the
/// owner is never one. Its members sit beside the creator's own
/// `type`: `{"type":"tool","template":…,"owner":…}`.
///
/// # What a 1.0.3 daemon wrote
///
/// A creator is kept wherever a thing's maker or a message's sender
/// is: on records, and in every agent's log, which is read strictly
/// and for good. A 1.0.3 daemon wrote a tool there in two shapes this
/// one writes neither of, and both are read. The rules:
///
/// 1. **`{"dependency":{"template":…,"owner":…}}`** is the tool of
///    that template and that owner: the same two members, one level
///    down.
/// 2. **`{"record":{"template":…,"index":…,"name":…}}`** was a tool
///    made by a request of its own, which had no owner. It is read as
///    the tool of that template that is nobody's in particular, its
///    index and its name let go: a tool that is no longer there, which
///    a creator may always name.
/// 3. **Read, never written.** Either is written again as this type
///    writes it, by whatever writes the record or sends the item on.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[derive(schemars::JsonSchema)]
pub struct Tool {
    /// The tool template the tool was made from, by id.
    pub template: String,
    /// Whose the tool is: see [`key::Owner`].
    pub owner: key::Owner,
}

/// Every shape a tool creator is read from: this daemon's, and the
/// two of 1.0.3.
#[derive(Deserialize)]
#[serde(untagged)]
enum Read {
    /// As this type writes it.
    Now {
        /// The template.
        template: String,
        /// The owner.
        owner: key::Owner,
    },
    /// Rule 1.
    Dependency {
        /// The 1.0.3 dependency tool.
        dependency: Dependency,
    },
    /// Rule 2.
    Record {
        /// The 1.0.3 tool on record.
        record: Record,
    },
}

/// A 1.0.3 dependency tool, as a creator named one.
#[derive(Deserialize)]
struct Dependency {
    /// The template.
    template: String,
    /// The owner.
    owner: key::Owner,
}

/// A 1.0.3 tool on record, as a creator named one: its `index` and its
/// `name` are members this reads past.
#[derive(Deserialize)]
struct Record {
    /// The template.
    template: String,
}

impl<'de> Deserialize<'de> for Tool {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Read::deserialize(deserializer)? {
            Read::Now { template, owner } => Tool { template, owner },
            Read::Dependency { dependency } => Tool {
                template: dependency.template,
                owner: dependency.owner,
            },
            Read::Record { record } => Tool {
                template: record.template,
                owner: key::Owner::Template,
            },
        })
    }
}
