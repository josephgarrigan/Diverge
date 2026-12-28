//! What keeps a compartment from being deleted.

use std::collections::HashSet;

use diverge_sdk::civilization::endpoints::postgres::compartments::{Compartment, Kind};
use sqlx::PgConnection;

use super::Entry;
use crate::store::Error;

/// What there is, now, that a compartment a delete of its own removes
/// would be kept for: loaded once, for one compartment or for all of
/// them. The rules of [`deletable`](Holds::deletable):
///
/// 1. **An `instance` compartment is never deletable.** It goes with
///    the agent or the tool it is of.
/// 2. **A `template` compartment is never deletable.** It goes with
///    the template, an agent's or a tool's, and with nothing else:
///    a tool template's is the template's own, whichever of its tools
///    come and go.
/// 3. **An agent's image's `image` compartment is deletable while no
///    agent template there is contains the image.** A deleted
///    template contains nothing.
/// 4. **A tool's image's `image` compartment is deletable while no
///    tool template there is contains the image**, likewise.
#[derive(Debug, Clone, Default)]
pub struct Holds {
    /// The images of the agent templates there are, by digest.
    agent_images: HashSet<String>,
    /// The images of the tool templates there are, by digest.
    tool_images: HashSet<String>,
}

impl Holds {
    /// What there is now.
    pub async fn load(conn: &mut PgConnection) -> Result<Holds, Error> {
        let agent_images: Vec<Option<String>> =
            sqlx::query_scalar("SELECT DISTINCT template->'image'->>'digest' FROM diverge.agents_templates WHERE NOT deleted")
                .fetch_all(&mut *conn)
                .await?;
        let tool_images: Vec<Option<String>> =
            sqlx::query_scalar("SELECT DISTINCT template->'image'->>'digest' FROM diverge.tools_templates WHERE NOT deleted")
                .fetch_all(&mut *conn)
                .await?;
        Ok(Holds {
            agent_images: agent_images.into_iter().flatten().collect(),
            tool_images: tool_images.into_iter().flatten().collect(),
        })
    }

    /// Whether a delete of the compartment would be allowed now,
    /// connections apart: the rules above.
    pub fn deletable(&self, entry: &Entry) -> bool {
        match (&entry.compartment, entry.kind) {
            // Rule 1.
            (Compartment::Instance(_), _) => false,
            // Rule 2.
            (Compartment::Template { .. }, _) => false,
            // Rule 3.
            (Compartment::Image { digest }, Kind::Agent) => !self.agent_images.contains(digest),
            // Rule 4.
            (Compartment::Image { digest }, Kind::Tool) => !self.tool_images.contains(digest),
        }
    }
}
