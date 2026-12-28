//! A pending request, as its row holds it, and reading the rows.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::requests::RequestId;
use diverge_sdk::civilization::endpoints::requests::create::client::request::To;
use rmcp::model::ContentBlock;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row as _};

use crate::store::Error;

/// One pending request.
#[derive(Debug, Clone)]
pub struct Pending {
    /// Its id.
    pub id: RequestId,
    /// Its content, as its creator wrote it.
    pub request: Vec<ContentBlock>,
    /// Whether it takes an answer.
    pub respondable: bool,
    /// Whom it addresses: the create's `to`.
    pub to: To,
    /// Who made it.
    pub creator: Creator,
    /// When.
    pub created: DateTime<Utc>,
}

/// The columns every query of the rows selects.
pub(super) const SELECT: &str = "SELECT id, request, respondable, addressed, creator, created FROM diverge.requests";

/// The pending request a row holds.
pub(super) fn pending(row: &PgRow) -> Result<Pending, Error> {
    let Json(request): Json<Vec<ContentBlock>> = row.try_get("request")?;
    let Json(to): Json<To> = row.try_get("addressed")?;
    let Json(creator): Json<Creator> = row.try_get("creator")?;
    Ok(Pending {
        id: RequestId(row.try_get("id")?),
        request,
        respondable: row.try_get("respondable")?,
        to,
        creator,
        created: row.try_get("created")?,
    })
}

/// Every pending request, oldest first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Pending>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} ORDER BY created, id"))).fetch_all(&mut *conn).await?;
    rows.iter().map(pending).collect()
}

/// The pending request of the id, if there is one.
pub async fn by_id(conn: &mut PgConnection, id: &RequestId) -> Result<Option<Pending>, Error> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE id = $1"))).bind(&id.0).fetch_optional(&mut *conn).await?;
    row.as_ref().map(pending).transpose()
}
