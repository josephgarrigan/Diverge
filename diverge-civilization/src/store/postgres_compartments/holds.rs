//! What keeps a compartment from being deleted.

use std::collections::HashSet;

use diverge_sdk::civilization::endpoints::postgres::compartments::Compartment;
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
/// 3. **An `image` compartment is deletable while no template there is,
///    an agent's or a tool's, contains the image.** A deleted template
///    contains nothing.
#[derive(Debug, Clone, Default)]
pub struct Holds {
    /// The images of the templates there are, by digest.
    images: HashSet<String>,
}

impl Holds {
    /// What there is now.
    pub async fn load(conn: &mut PgConnection) -> Result<Holds, Error> {
        let images: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT template->'image'->>'digest' FROM diverge.agents_templates WHERE NOT deleted \
             UNION SELECT template->'image'->>'digest' FROM diverge.tools_templates WHERE NOT deleted",
        )
        .fetch_all(&mut *conn)
        .await?;
        Ok(Holds { images: images.into_iter().flatten().collect() })
    }

    /// Whether a delete of the compartment would be allowed now,
    /// connections apart: the rules above.
    pub fn deletable(&self, entry: &Entry) -> bool {
        match &entry.compartment {
            // Rule 1.
            Compartment::Instance(_) => false,
            // Rule 2.
            Compartment::Template { .. } => false,
            // Rule 3.
            Compartment::Image { digest } => !self.images.contains(digest),
        }
    }
}
