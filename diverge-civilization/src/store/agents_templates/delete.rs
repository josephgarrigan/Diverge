//! Deleting a agent template.

use sqlx::PgConnection;

use crate::store::Error;

/// Mark the template deleted and clear its tags; the row stays, so a
/// create of the same template later is this one again. The tool templates
/// it listed are listed by it no more. Whether an
/// agent was made from it is the caller's to have checked.
pub async fn delete(conn: &mut PgConnection, id: &str) -> Result<(), Error> {
    sqlx::query("UPDATE diverge.agents_templates SET deleted = true, tags = '{}' WHERE id = $1")
        .bind(id)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM diverge.agents_templates_tools WHERE agents_template = $1").bind(id).execute(&mut *conn).await?;
    Ok(())
}
