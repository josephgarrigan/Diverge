//! Remote civilizations' records, kept and read.

use chrono::{DateTime, Utc};
use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::civilizations::{Civilization, CivilizationId};
use diverge_sdk::shared::Identity;
use sqlx::types::Json;
use sqlx::{Connection as _, PgConnection, Row as _};

use crate::store::{Error, identities};

/// One remote civilization's record, as kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// The ID: the hash of `civilization` and `identity`.
    pub id: CivilizationId,
    /// What it is.
    pub description: String,
    /// The remote, by the identity it answers as.
    pub civilization: Identity,
    /// Our account there: the identity this civilization presents.
    pub identity: Identity,
    /// Where it is dialled: empty, it is not dialled.
    pub address: String,
    /// Its tags, sorted.
    pub tags: Vec<String>,
    /// When it was added.
    pub created: DateTime<Utc>,
    /// Who added it.
    pub creator: Creator,
}

impl Record {
    /// The record as a get and a list report it, with the
    /// `connections` open to it now.
    pub fn report(&self, connections: u64) -> Civilization {
        Civilization {
            id: self.id,
            description: self.description.clone(),
            civilization: self.civilization.clone(),
            identity: self.identity.clone(),
            address: self.address.clone(),
            tags: self.tags.clone(),
            created: self.created,
            creator: self.creator.clone(),
            connections,
        }
    }
}

/// What a new record is made of: everything of a [`Record`] but its ID,
/// which [`create`] computes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct New {
    /// What it is.
    pub description: String,
    /// The remote, by the identity it answers as.
    pub civilization: Identity,
    /// Our account there: the identity this civilization presents.
    pub identity: Identity,
    /// Where it is dialled.
    pub address: String,
    /// Its tags, sorted.
    pub tags: Vec<String>,
    /// When it is added.
    pub created: DateTime<Utc>,
    /// Who adds it.
    pub creator: Creator,
}

/// An ID as its column holds it: the `u64` bit-cast to the `BIGINT`
/// Postgres has, so every ID has one column value, and back by
/// [`from_column`].
pub fn to_column(id: CivilizationId) -> i64 {
    id.0 as i64
}

/// An ID out of its column: the inverse of [`to_column`].
pub fn from_column(column: i64) -> CivilizationId {
    CivilizationId(column as u64)
}

/// The columns a record is read from.
const COLUMNS: &str = "id, description, civilization_issuer, civilization_subject, identity_issuer, identity_subject, address, tags, created, creator";

/// A record out of its row.
fn record(row: &sqlx::postgres::PgRow) -> Result<Record, Error> {
    let Json(creator): Json<Creator> = row.try_get("creator")?;
    Ok(Record {
        id: from_column(row.try_get("id")?),
        description: row.try_get("description")?,
        civilization: Identity { issuer: row.try_get("civilization_issuer")?, subject: row.try_get("civilization_subject")? },
        identity: Identity { issuer: row.try_get("identity_issuer")?, subject: row.try_get("identity_subject")? },
        address: row.try_get("address")?,
        tags: row.try_get("tags")?,
        created: row.try_get("created")?,
        creator,
    })
}

/// Keep `new` under the ID of what it reaches and as whom —
/// [`CivilizationId::of`] — and hand the ID back, `true` beside it; `false`,
/// and nothing kept, when a record of that ID is kept already: the same
/// remote, as the same account. The record kept is left as it is,
/// its address too: that is an edit's to change.
pub async fn create(conn: &mut PgConnection, new: &New) -> Result<(CivilizationId, bool), Error> {
    let id = CivilizationId::of(&new.civilization, &new.identity);
    let mut tx = conn.begin().await?;
    // A delete of the identity under way ends first, and one that comes
    // after finds this record.
    identities::lock(&mut tx, &new.identity).await?;
    let added = sqlx::query(
        "INSERT INTO diverge.civilizations (id, description, civilization_issuer, civilization_subject, identity_issuer, identity_subject, address, tags, created, creator) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) ON CONFLICT (id) DO NOTHING",
    )
    .bind(to_column(id))
    .bind(&new.description)
    .bind(&new.civilization.issuer)
    .bind(&new.civilization.subject)
    .bind(&new.identity.issuer)
    .bind(&new.identity.subject)
    .bind(&new.address)
    .bind(&new.tags)
    .bind(new.created)
    .bind(Json(&new.creator))
    .execute(&mut *tx)
    .await?
    .rows_affected();
    tx.commit().await?;
    Ok((id, added == 1))
}

/// The record of `id`, if there is one; `lock` takes its row for the
/// transaction.
pub async fn by_id(conn: &mut PgConnection, id: CivilizationId, lock: bool) -> Result<Option<Record>, Error> {
    let lock = if lock { " FOR UPDATE" } else { "" };
    let row = sqlx::query(sqlx::AssertSqlSafe(format!("SELECT {COLUMNS} FROM diverge.civilizations WHERE id = $1{lock}")))
        .bind(to_column(id))
        .fetch_optional(&mut *conn)
        .await?;
    row.as_ref().map(record).transpose()
}

/// Every record, oldest first.
pub async fn all(conn: &mut PgConnection) -> Result<Vec<Record>, Error> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!("SELECT {COLUMNS} FROM diverge.civilizations ORDER BY created, id"))).fetch_all(&mut *conn).await?;
    rows.iter().map(record).collect()
}

/// Write `description` and `address` over the kept record of `id`: the
/// two members of a record an edit changes, since the rest is its ID.
pub async fn edit(conn: &mut PgConnection, id: CivilizationId, description: &str, address: &str) -> Result<(), Error> {
    sqlx::query("UPDATE diverge.civilizations SET description = $2, address = $3 WHERE id = $1")
        .bind(to_column(id))
        .bind(description)
        .bind(address)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Make the record's tags exactly `tags`, sorted and deduplicated by
/// the caller.
pub async fn set_tags(conn: &mut PgConnection, id: CivilizationId, tags: &[String]) -> Result<(), Error> {
    sqlx::query("UPDATE diverge.civilizations SET tags = $2 WHERE id = $1")
        .bind(to_column(id))
        .bind(tags)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// Delete the record of `id`.
pub async fn delete(conn: &mut PgConnection, id: CivilizationId) -> Result<(), Error> {
    sqlx::query("DELETE FROM diverge.civilizations WHERE id = $1").bind(to_column(id)).execute(&mut *conn).await?;
    Ok(())
}
