//! Which kinds of item a logs read is narrowed to.

use serde::{Deserialize, Serialize};

use super::ItemType;

/// The kinds of item a logs read sends: those listed, every one but
/// those listed, or every one. Exactly one of the three, by shape. In
/// a request it is flattened, so `include` and `exclude` are the
/// request's own members and not an object beneath one. The rules:
///
/// 1. **One of three shapes.** Untagged: the member `include` and no
///    `exclude`; the member `exclude` and no `include`; or neither.
///    Each is a variant, and a variant admits no member it does not
///    name.
/// 2. **`include`** sends an item whose kind is any one of those
///    listed. An empty list sends nothing.
/// 3. **`exclude`** sends an item whose kind is none of those listed.
///    An empty list sends every item.
/// 4. **Neither** is no narrowing: every kind is sent, as if every
///    kind were included and none excluded.
/// 5. **Both is none of the three**, and does not decode. So is a
///    member that is no list of kinds. Neither is ever read as another
///    shape.
/// 6. **A member the request does not name is none of the three
///    either**: flattened into a request, this is handed every member
///    the request's own fields did not take, and no variant admits
///    one it does not name.
/// 7. **A kind is its name**, as the item's own `type` carries it: see
///    [`ItemType`]. A kind the log read does not have is listed to no
///    effect: included, it matches nothing; excluded, it rules nothing
///    out.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "LogsTypes")]
#[serde(untagged)]
pub enum Types {
    /// Only these kinds: rule 2.
    Include(Include),
    /// Every kind but these: rule 3.
    Exclude(Exclude),
    /// Every kind: rule 4.
    Every(Every),
}

/// Only the kinds listed: `include`, and no other member.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "LogsTypesInclude")]
#[serde(deny_unknown_fields)]
pub struct Include {
    /// The kinds sent.
    pub include: Vec<ItemType>,
}

/// Every kind but those listed: `exclude`, and no other member.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "LogsTypesExclude")]
#[serde(deny_unknown_fields)]
pub struct Exclude {
    /// The kinds not sent.
    pub exclude: Vec<ItemType>,
}

/// Every kind: no member at all.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "LogsTypesEvery")]
#[serde(deny_unknown_fields)]
pub struct Every {}

/// Every kind: rule 4.
impl Default for Types {
    fn default() -> Self {
        Types::Every(Every {})
    }
}

impl Types {
    /// Whether an item of the kind `name` is sent: rules 2 to 4 and 7.
    pub fn admits(&self, name: &str) -> bool {
        match self {
            Types::Include(Include { include }) => include.iter().any(|kind| kind.name() == name),
            Types::Exclude(Exclude { exclude }) => !exclude.iter().any(|kind| kind.name() == name),
            Types::Every(Every {}) => true,
        }
    }
}
