//! Appending one item to a log, or counting it on the latest.

use chrono::{DateTime, SubsecRound as _, Utc};
use sqlx::types::Json;
use sqlx::{PgConnection, Row as _};

use super::{Book, Entry, Error, repeats, restored, stored, unsigned};

/// Keep `item` in `book`'s log, and hand back the `logs_index` it is
/// kept at. The caller holds the log's live lock across this, so that
/// two land one after the other and are numbered so. The rules:
///
/// 1. **An error the same as the latest entry is counted on it**, as
///    [Repeats](diverge_sdk::civilization::agent_log::Error#repeats) states:
///    the latest entry is read, counted once more, its `latest` now,
///    and written in its place; its index is the one handed back. Only
///    an error has the latest entry read, and only one that is an error
///    is sent. The two are compared as the database keeps them.
/// 2. **Anything else is appended**, numbered one past the last and
///    stamped now: one statement.
/// 3. **Now is to the microsecond**, which is what the database keeps.
///
/// Each write is one statement, so a caller cancelled midway leaves it
/// done whole or not at all.
pub async fn append<B: Book>(conn: &mut PgConnection, book: B, item: <B::Entry as Entry>::Item) -> Result<u64, Error> {
    // Rule 3.
    let now = Utc::now().trunc_subsecs(6);
    // Rule 1.
    if B::Entry::error_of(&item).is_some()
        && let Some(index) = counted(conn, book, &item, now).await?
    {
        return Ok(index);
    }
    // Rule 2. The database numbers it, and its number is no part of
    // what is written of the item.
    let entry = B::Entry::wrap(0, now, item);
    let index: i32 = sqlx::query_scalar(
        "INSERT INTO diverge.logs (index, created, owner, owner_type, type, item)
         SELECT COALESCE(MAX(index), 0) + 1, $3, $1, $2::TEXT::diverge.log_owner_type, $4::TEXT::diverge.log_type, $5
           FROM diverge.logs WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
         RETURNING index",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(now)
    .bind(B::Entry::kind(entry.item()))
    .bind(Json(stored(entry.item()).map_err(Error::Json)?))
    .fetch_one(&mut *conn)
    .await?;
    Ok(unsigned(index))
}

/// Rule 1: `item` counted on the latest entry of `book`'s log, kept at
/// `now`, where that entry is the same error — its index; `None`, and
/// nothing written, where it is not, or the log holds nothing.
async fn counted<B: Book>(conn: &mut PgConnection, book: B, item: &<B::Entry as Entry>::Item, now: DateTime<Utc>) -> Result<Option<u64>, Error> {
    let kind = B::Entry::kind(item);
    let row = sqlx::query(
        "SELECT index, created, item::TEXT AS item
           FROM (SELECT index, created, type, item FROM diverge.logs
                  WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
                  ORDER BY index DESC LIMIT 1) AS latest
          WHERE type = $3::TEXT::diverge.log_type",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(kind)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let index: i32 = row.try_get("index")?;
    let kept = restored(kind, row.try_get("item")?).map_err(Error::Json)?;
    let mut latest = B::Entry::read(unsigned(index), row.try_get("created")?, kept);
    let new = restored(kind, &stored(item).map_err(Error::Json)?.to_string()).map_err(Error::Json)?;
    if !repeats(&latest, &new) {
        return Ok(None);
    }
    latest.count(1, now);
    sqlx::query(
        "UPDATE diverge.logs SET item = $4
          WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index = $3",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(index)
    .bind(Json(stored(latest.item()).map_err(Error::Json)?))
    .execute(&mut *conn)
    .await?;
    Ok(Some(unsigned(index)))
}
