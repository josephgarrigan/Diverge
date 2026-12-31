//! Changing an account's own columns.

use diverge_sdk::civilization::authorizer::Authorizer;
use sqlx::PgConnection;
use sqlx::types::Json;

use crate::store::{AccountId, Error};

/// An account's own columns, as they are to be: the whole of them,
/// since an edit is applied whole. The identity is not among them: an
/// account is its identity, and another identity is another account.
#[derive(Debug, Clone)]
pub struct Columns {
    /// What the account is for.
    pub description: Option<String>,
    /// Its authorizer. Which tool that is, is
    /// [`named`](crate::store::tools::named)'s to keep.
    pub authorizer: Authorizer,
}

/// Write the columns.
pub async fn update(conn: &mut PgConnection, id: AccountId, columns: &Columns) -> Result<(), Error> {
    sqlx::query("UPDATE diverge.accounts SET description = $2, authorizer = $3 WHERE id = $1")
        .bind(id.0)
        .bind(&columns.description)
        .bind(Json(&columns.authorizer))
        .execute(&mut *conn)
        .await?;
    Ok(())
}
