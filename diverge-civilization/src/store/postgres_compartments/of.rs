//! Whether what a compartment would be of is there.

use diverge_sdk::civilization::endpoints::postgres::compartments::Kind;
use sqlx::PgConnection;

use crate::store::Error;

/// Whether the template a `template` compartment would be of is
/// there: an agent's or a tool's, on record and not deleted.
pub async fn template_exists(conn: &mut PgConnection, kind: Kind, template: &str) -> Result<bool, Error> {
    let query = match kind {
        Kind::Agent => "SELECT 1 FROM diverge.agents_templates WHERE id = $1 AND NOT deleted",
        Kind::Tool => "SELECT 1 FROM diverge.tools_templates WHERE id = $1 AND NOT deleted",
    };
    Ok(sqlx::query(query).bind(template).fetch_optional(&mut *conn).await?.is_some())
}

/// The kind of the image an `image` compartment would be of, by its
/// digest, or `None` where no template there is contains it: an
/// image an agent template that is not deleted contains is an
/// agent's, and one a tool template that is not deleted contains a
/// tool's. A document says which an image is, so none is both.
pub async fn image_kind(conn: &mut PgConnection, digest: &str) -> Result<Option<Kind>, Error> {
    let found = [
        (Kind::Agent, "SELECT 1 FROM diverge.agents_templates WHERE NOT deleted AND template->'image'->>'digest' = $1 LIMIT 1"),
        (Kind::Tool, "SELECT 1 FROM diverge.tools_templates WHERE NOT deleted AND template->'image'->>'digest' = $1 LIMIT 1"),
    ];
    for (kind, query) in found {
        if sqlx::query(query).bind(digest).fetch_optional(&mut *conn).await?.is_some() {
            return Ok(Some(kind));
        }
    }
    Ok(None)
}
