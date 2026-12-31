//! Loading agent templates.

use sqlx::PgConnection;

use super::Record;
use super::row::{self, ORDER, SELECT};
use crate::store::Error;

/// Every live agent template, oldest first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Record>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE NOT deleted {ORDER}"))).fetch_all(&mut *conn).await?;
    rows.iter().map(row::record).collect()
}

/// The live template with the id, if any. With `lock`, its row is
/// locked for the transaction.
pub async fn by_id(conn: &mut PgConnection, id: &str, lock: bool) -> Result<Option<Record>, Error> {
    let locking = if lock { " FOR UPDATE" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE id = $1 AND NOT deleted{locking}")))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(row::record).transpose()
}

/// Whether any agent template lists the tool template.
pub async fn lists(conn: &mut PgConnection, tool_template: &str) -> Result<bool, Error> {
    Ok(sqlx::query("SELECT 1 FROM diverge.agents_templates_tools WHERE tools_template = $1 LIMIT 1")
        .bind(tool_template)
        .fetch_optional(&mut *conn)
        .await?
        .is_some())
}
