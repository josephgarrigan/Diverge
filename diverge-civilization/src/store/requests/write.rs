//! Making, answering and ending the rows.

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::requests::RequestId;
use diverge_sdk::civilization::endpoints::requests::create::client::request::To;
use rmcp::model::ContentBlock;
use sqlx::PgConnection;
use sqlx::types::Json;

use super::{Pending, SELECT, pending};
use crate::store::Error;

/// The request's row, made now.
pub async fn insert(conn: &mut PgConnection, id: &RequestId, request: &[ContentBlock], respondable: bool, to: &To, creator: &Creator) -> Result<(), Error> {
    sqlx::query("INSERT INTO diverge.requests (id, request, respondable, addressed, creator) VALUES ($1, $2, $3, $4, $5)")
        .bind(&id.0)
        .bind(Json(request))
        .bind(respondable)
        .bind(Json(to))
        .bind(Json(creator))
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// The request of the id, answered: its row deleted and handed back,
/// where it is pending and takes an answer. `None` where it is not —
/// another answer took it first, its creator's scope ended, or it
/// takes none — and nothing changed. One statement, so two answers at
/// once are one row taken and one none.
pub async fn take(conn: &mut PgConnection, id: &RequestId) -> Result<Option<Pending>, Error> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "WITH taken AS (DELETE FROM diverge.requests WHERE id = $1 AND respondable RETURNING *) {}",
        SELECT.replace("FROM diverge.requests", "FROM taken")
    )))
    .bind(&id.0)
    .fetch_optional(&mut *conn)
    .await?;
    row.as_ref().map(pending).transpose()
}

/// The request of the id ended: its creator's scope is over. Nothing,
/// where an answer took it already.
pub async fn delete(conn: &mut PgConnection, id: &RequestId) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.requests WHERE id = $1").bind(&id.0).execute(&mut *conn).await?;
    Ok(())
}

/// Every row deleted: the civilization's start, when no creator's scope is
/// open.
pub async fn clear(conn: &mut PgConnection) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.requests").execute(&mut *conn).await?;
    Ok(())
}
