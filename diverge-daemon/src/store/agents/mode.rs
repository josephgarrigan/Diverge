//! How an agent is kept running, by its template's image.

use diverge_sdk::shared::containers::info::Mode;
use sqlx::{PgConnection, Row as _};

use crate::store::{AgentId, Error};

/// Every agent's id, joined to the `mode` its template's image's
/// document says. An agent's template never changes, so neither does
/// its mode: it is fixed for the agent's life.
const SELECT: &str = "SELECT a.id, i.document->>'mode' AS mode \
     FROM diverge.agents a \
     JOIN diverge.agents_templates t ON t.id = a.template \
     JOIN diverge.image_info i ON i.digest = t.template->'image'->>'digest'";

/// The mode the agent's image says: `None` for an agent that is gone,
/// whose template is, or whose image's document is not on record.
pub async fn mode(conn: &mut PgConnection, id: AgentId) -> Result<Option<Mode>, Error> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE a.id = $1")))
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(match row {
        Some(row) => named(row.try_get("mode")?),
        None => None,
    })
}

/// Every eager agent on record, by id.
pub async fn eager(conn: &mut PgConnection) -> Result<Vec<AgentId>, Error> {
    let rows = sqlx::query(SELECT).fetch_all(&mut *conn).await?;
    let mut eager = Vec::new();
    for row in rows {
        if named(row.try_get("mode")?) == Some(Mode::Eager) {
            eager.push(AgentId(row.try_get("id")?));
        }
    }
    Ok(eager)
}

/// The mode a word of the document names, or `None` for a word that
/// is neither.
fn named(word: Option<String>) -> Option<Mode> {
    match word.as_deref() {
        Some("lazy") => Some(Mode::Lazy),
        Some("eager") => Some(Mode::Eager),
        _ => None,
    }
}
