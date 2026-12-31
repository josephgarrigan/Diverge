//! Loading accounts.

use diverge_sdk::shared::Identity;
use sqlx::{PgConnection};

use super::row::{self, ORDER, SELECT};
use super::Account;
use crate::store::{AccountId, Error};

/// Every account, oldest created first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Account>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} {ORDER}"))).fetch_all(&mut *conn).await?;
    rows.iter().map(row::account).collect()
}

/// The account with the id, if any.
pub async fn by_id(conn: &mut PgConnection, id: AccountId) -> Result<Option<Account>, Error> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE a.id = $1")))
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(row::account).transpose()
}

/// The account `identity` is, if any. With `lock`, its row is locked for the
/// transaction first, so that two edits of one account take turns.
pub async fn by_identity(conn: &mut PgConnection, identity: &Identity, lock: bool) -> Result<Option<Account>, Error> {
    let locking = if lock { " FOR UPDATE" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("{SELECT} WHERE a.issuer = $1 AND a.subject = $2{locking}")))
        .bind(&identity.issuer)
        .bind(&identity.subject)
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(row::account).transpose()
}
