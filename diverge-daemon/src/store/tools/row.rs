//! Reading a tool's row, with its template and its image's document.

use chrono::{DateTime, Utc};
use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::tools::templates::Template;
use diverge_sdk::shared::containers::info::Document;
use diverge_sdk::shared::permission::Grant;
use sqlx::Row as _;
use sqlx::postgres::PgRow;
use sqlx::types::Json;

use super::{Tool, scope_of};
use crate::store::{AgentId, Error, ToolId};

/// A tool of this daemon whole: its row, its template's body and its
/// image's document. A `remote` row joins nothing here — another
/// daemon's tool has no template on this one, though its template's id
/// may be one this daemon has too — so no query built on this reads
/// one.
pub(super) const SELECT: &str = "SELECT t.id, t.template, d.template AS declared, i.document AS document, t.scope, t.owner_agent, t.tags, t.permissions, t.last_deployed, t.last_active, t.created, t.creator \
     FROM diverge.tools t JOIN diverge.tools_templates d ON d.id = t.template AND t.scope <> 'remote' \
     JOIN diverge.image_info i ON i.digest = d.template->'image'->>'digest'";

/// The order a list is in.
pub(super) const ORDER: &str = "ORDER BY t.created, t.id";

/// One row of [`SELECT`].
pub(super) fn tool(row: &PgRow) -> Result<Tool, Error> {
    let scope: String = row.try_get("scope")?;
    let Some(scope) = scope_of(&scope) else {
        return Err(Error::Json(serde::de::Error::custom(format!("`{scope}` is not a tool's scope"))));
    };
    let owner_agent: Option<i64> = row.try_get("owner_agent")?;
    let Json(declared): Json<Template> = row.try_get("declared")?;
    let Json(document): Json<Document> = row.try_get("document")?;
    let Document::Tool(document) = document else {
        return Err(Error::Json(serde::de::Error::custom("the image's document is not a tool's")));
    };
    let Json(creator): Json<Creator> = row.try_get("creator")?;
    let Json(permissions): Json<Vec<Grant>> = row.try_get("permissions")?;
    let created: DateTime<Utc> = row.try_get("created")?;
    Ok(Tool {
        id: ToolId(row.try_get("id")?),
        template: row.try_get("template")?,
        declared,
        document,
        scope,
        owner_agent: owner_agent.map(AgentId),
        tags: row.try_get("tags")?,
        permissions,
        last_deployed: row.try_get("last_deployed")?,
        last_active: row.try_get("last_active")?,
        created,
        creator,
    })
}
