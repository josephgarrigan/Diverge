//! One compartment, as a request names it and the daemon answers it.

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::daemon::endpoints::postgres::Container;
use crate::shared::canonical;

pub use crate::container_proxy::inside::Scope;

/// One compartment: what a container's connection reaches on the
/// listener of its scope, `instance`, `template` or `image`.
/// Externally tagged on the wire, snake case, the member naming which
/// of the three it is:
///
/// - `{"instance":{"agent":{…}}}`, `{"instance":{"tool":{…}}}` or
///   `{"instance":{"dependency":{"template":…,"owner":{"agent":{…}}}}}`:
///   one container's own, see [`Container`].
/// - `{"template":{"kind":…,"template":…}}`: every container's made
///   from one template, the template by id.
/// - `{"image":{"digest":…}}`: every container's of one image, the
///   image by digest.
///
/// # Whose each is
///
/// | container | `instance` | `template` | `image` |
/// |---|---|---|---|
/// | an agent | the agent | its agent template | its image |
/// | a standalone tool | the tool | its tool template | its image |
/// | a dependency tool, scope `instance` | the agent and the dependency template | the dependency template | its image |
/// | a dependency tool, scope `template` | none: the connection is refused | the dependency template | its image |
///
/// A request names an agent either way, by name or by template and
/// index; the daemon answers the form that always names, template and
/// index. A filter and a grant match the answered form alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Compartment {
    /// One container's own: see [`Container`]. A dependency tool's
    /// owner is an agent, never `"template"`: a template-scoped tool has none.
    Instance(Container),
    /// Every container's made from one template.
    Template {
        /// What the template makes: see [`Kind`].
        kind: Kind,
        /// The template, by id.
        template: String,
    },
    /// Every container's of one image.
    Image {
        /// The image, by digest.
        digest: String,
    },
}

impl Compartment {
    /// The compartment's name in Postgres: its database's, and its
    /// owner role's. `d`, then the first sixteen bytes of the
    /// SHA-256 of the compartment's
    /// [canonical bytes](crate::shared::canonical::bytes) — an agent in
    /// it by its template and index — as one 128-bit number written in
    /// base 36, `0`–`9` then `a`–`z`, to twenty-five digits, zeros
    /// leading. Twenty-six bytes of `[a-z0-9]`: stable, safe to write
    /// as a bare identifier — the `d` makes it begin with a letter,
    /// which an unquoted name must and a base-36 number may not — and
    /// short enough that `_` and a
    /// role's name of up to
    /// [`ROLE_MAX_LEN`](crate::container_proxy::inside::ROLE_MAX_LEN)
    /// bytes still fit Postgres's sixty-three. The daemon names the
    /// compartment by it, and a container computes it from what it was
    /// registered with, see
    /// [`role_name`](crate::container_proxy::inside::role_name).
    pub fn name(&self) -> String {
        let bytes = canonical::bytes(self).unwrap_or_default();
        let digest = Sha256::digest(&bytes);
        let mut value = u128::from_be_bytes(digest[..16].try_into().unwrap_or([0; 16]));
        let mut digits = [b'0'; BASE36_WIDTH];
        for digit in digits.iter_mut().rev() {
            *digit = BASE36[(value % 36) as usize];
            value /= 36;
        }
        let mut name = String::with_capacity(1 + BASE36_WIDTH);
        name.push('d');
        name.extend(digits.iter().map(|&digit| char::from(digit)));
        name
    }

    /// Which of a container's three scopes this is.
    pub fn scope(&self) -> Scope {
        match self {
            Compartment::Instance(_) => Scope::Instance,
            Compartment::Template { .. } => Scope::Template,
            Compartment::Image { .. } => Scope::Image,
        }
    }
}

/// What kind of container a compartment is of: the family of the
/// container that first reached it. Snake case on the wire:
/// `"agent"`, `"standalone_tool"`, `"dependency_tool"`. It is not the
/// `type` of an image's document, which is `agent` or `tool`: an
/// `image` compartment of a tool's image is one compartment, whichever
/// of the two tool families reached it first, and both reach it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "PostgresCompartmentKind")]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// An agent's.
    Agent,
    /// A standalone tool's.
    StandaloneTool,
    /// A dependency tool's.
    DependencyTool,
}

/// The digits of base 36, in order of their value.
const BASE36: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// How many base-36 digits a 128-bit number takes at most: 36 to the
/// 25th exceeds 2 to the 128th, and 36 to the 24th does not.
const BASE36_WIDTH: usize = 25;
