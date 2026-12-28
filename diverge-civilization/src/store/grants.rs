//! What an account may do, read fresh.

use diverge_sdk::civilization::grant::Grant;
use diverge_sdk::shared::Identity;
use sqlx::types::Json;
use sqlx::{PgConnection, Row as _};

use super::{AccountId, Error};

/// What an account may do.
#[derive(Debug)]
pub struct Held {
    /// The identity it is served under.
    pub identity: Identity,
    /// Whether it is an administrator, which holds every grant there is.
    pub admin: bool,
    /// Every grant of every role it holds, in no order: none for an
    /// administrator, whose roles are not read.
    pub grants: Vec<Grant>,
}

/// What an account may do — or `None` when no account has the
/// id, which is an account deleted since its client was admitted.
///
/// Read for every request rather than once at admission, so that a
/// role edited, a role given or taken, or an account renamed applies
/// to the account's next request, as the wire says it does.
pub async fn of_account(conn: &mut PgConnection, id: AccountId) -> Result<Option<Held>, Error> {
    let Some(row) = sqlx::query("SELECT issuer, subject, admin FROM diverge.accounts WHERE id = $1")
        .bind(id.0)
        .fetch_optional(&mut *conn)
        .await?
    else {
        return Ok(None);
    };
    let identity = Identity { issuer: row.try_get("issuer")?, subject: row.try_get("subject")? };
    if row.try_get("admin")? {
        return Ok(Some(Held { identity, admin: true, grants: Vec::new() }));
    }
    let rows = sqlx::query(
        "SELECT r.grants FROM diverge.roles r JOIN diverge.account_roles ar ON ar.role = r.id WHERE ar.account = $1",
    )
    .bind(id.0)
    .fetch_all(&mut *conn)
    .await?;
    let mut grants = Vec::new();
    for row in rows {
        let Json(held): Json<Vec<Grant>> = row.try_get("grants")?;
        grants.extend(held);
    }
    Ok(Some(Held { identity, admin: false, grants }))
}
