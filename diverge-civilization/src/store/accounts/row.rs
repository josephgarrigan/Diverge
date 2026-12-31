//! Reading an account off a row.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::authorizer::Authorizer;
use diverge_sdk::civilization::creator::Creator;
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::Row as _;

use diverge_sdk::shared::Identity;

use super::Account;
use crate::store::{AccountId, Error};

/// The columns every account query selects.
pub(super) const SELECT: &str = "SELECT a.id, a.issuer, a.subject, a.description, a.authorizer, a.tags, a.last_connected, a.created, a.creator, a.admin \
     FROM diverge.accounts a";

/// The order: oldest first.
pub(super) const ORDER: &str = "ORDER BY a.created, a.id";

/// The account a row of [`SELECT`] holds.
pub(super) fn account(row: &PgRow) -> Result<Account, Error> {
    let Json(authorizer): Json<Authorizer> = row.try_get("authorizer")?;
    let creator: Option<Json<Creator>> = row.try_get("creator")?;
    let created: DateTime<Utc> = row.try_get("created")?;
    Ok(Account {
        id: AccountId(row.try_get("id")?),
        identity: Identity { issuer: row.try_get("issuer")?, subject: row.try_get("subject")? },
        description: row.try_get("description")?,
        authorizer,
        tags: row.try_get("tags")?,
        last_connected: row.try_get("last_connected")?,
        created,
        creator: creator.map(|Json(creator)| creator),
        admin: row.try_get("admin")?,
    })
}
