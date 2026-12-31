//! Writing one item to a log, or counting it on the latest.

use chrono::{DateTime, SubsecRound as _, Utc};
use sqlx::{AssertSqlSafe, PgConnection, Row as _};

use super::{Book, Entry, Error, count_on, repeats, restored, signed, stored};

/// An item as the database is to have it.
#[derive(Debug)]
pub struct Prepared {
    /// Its type.
    kind: &'static str,
    /// Its other members, as JSON.
    text: String,
    /// Whether it is an error, which the latest entry may be counted
    /// again for.
    error: bool,
    /// The number of the entry it finishes, where it finishes one.
    answers: Option<u64>,
    /// What it is one with other entries by, where it may be.
    joins: Option<String>,
}

/// `item`, kept at `created`, as the database is to have it: see
/// [`stored`].
pub fn prepared<B: Book>(created: DateTime<Utc>, item: <B::Entry as Entry>::Item) -> Result<Prepared, Error> {
    // Its number is no part of what is written of it.
    let entry = B::Entry::wrap(0, created, item);
    let kind = B::Entry::kind(entry.item());
    let text = stored(entry.item()).map_err(Error::Json)?.to_string();
    Ok(Prepared {
        kind,
        text,
        error: B::Entry::error_of(entry.item()).is_some(),
        answers: B::Entry::answers(entry.item()),
        joins: B::Entry::joins(entry.item()),
    })
}

/// Keep `item` in `book`'s log now, one past the last number it has
/// given, and hand back its `logs_index`, as [`put`] does: for a log that nothing is live
/// beside, on the caller's transaction. A live log is written through
/// [`Live`](super::Live).
pub async fn append<B: Book>(conn: &mut PgConnection, book: B, item: <B::Entry as Entry>::Item) -> Result<Option<u64>, Error> {
    let created = Utc::now().trunc_subsecs(6);
    let last = count_on(conn, book).await?;
    put(conn, book, last, created, &prepared::<B>(created, item)?).await
}

/// Write `item`, kept at `created`, in `book`'s log, whose last number
/// is `last`, and hand back the `logs_index` it is kept at. One writer
/// writes a log, one item after another. The rules:
///
/// 1. **An error the same as the latest entry is counted on it**, as
///    [Repeats](diverge_sdk::civilization::agent_log::Error#repeats) states:
///    the latest entry is read, counted once more, its `latest`
///    `created`, and written in its place; its index is the one handed
///    back. Only an error has the latest entry read, and only one that
///    is an error is sent. The two are compared as the database keeps
///    them. An entry a [`delete`](super::delete) is taking, or took
///    since it was read, is none to count on, and none to wait for: the
///    error is then an entry of its own, so it is never lost.
/// 2. **Anything else is an entry of its own**, numbered one past
///    `last`.
/// 3. **Written again, it is written once.** The same item, `created`
///    and `last` are put again where the write before seemed to fail. If
///    it landed, its number is taken, and by it alone, since nobody else
///    writes the log; or the latest entry is counted as of `created`
///    already. Either is left as it is, and nothing is counted on
///    an entry another follows.
/// 4. **For an owner on record alone**: `None` where it is not, and
///    nothing is written. Its row is locked against being deleted by the
///    statement that writes the entry, until the entry is committed. So
///    a delete under way is waited for, and the entry kept only where
///    that did not commit; and one that begins later commits after the
///    entry is there, and finds it as it removes the log. An edit that
///    has the row locked is waited for too, so nobody holds one locked
///    while waiting for a log.
///
/// Each write is one statement, so a caller cancelled midway leaves it
/// done whole or not at all.
pub async fn put<B: Book>(conn: &mut PgConnection, book: B, last: u64, created: DateTime<Utc>, item: &Prepared) -> Result<Option<u64>, Error> {
    // Rule 1.
    if item.error && counted(conn, book, last, created, item).await? {
        return Ok(Some(last));
    }
    // Rules 2 to 4.
    let index = last + 1;
    let on_record: bool = sqlx::query_scalar(AssertSqlSafe(format!(
        "WITH record AS MATERIALIZED (SELECT id FROM {} WHERE id = $3 FOR KEY SHARE),
              entry AS (
                  INSERT INTO diverge.logs (index, created, owner, owner_type, type, item, answers, latest, joins)
                  SELECT $1, $2, id, $4::TEXT::diverge.log_owner_type, $5::TEXT::diverge.log_type, $6::TEXT::JSON, $7, $8, $9 FROM record
                  ON CONFLICT (owner, owner_type, index) DO NOTHING
              )
         SELECT EXISTS (SELECT 1 FROM record)",
        B::RECORDS,
    )))
    .bind(signed(index))
    .bind(created)
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(item.kind)
    .bind(item.text.as_str())
    .bind(item.answers.map(signed))
    .bind(item.error.then_some(created))
    .bind(item.joins.as_deref())
    .fetch_one(&mut *conn)
    .await?;
    Ok(on_record.then_some(index))
}

/// Rule 1: `item` counted on the entry of `book`'s log numbered `last`,
/// where that entry is the same error. Whether it was; nothing is
/// written where it is not, or there is none, or a delete has it.
async fn counted<B: Book>(conn: &mut PgConnection, book: B, last: u64, created: DateTime<Utc>, item: &Prepared) -> Result<bool, Error> {
    let row = sqlx::query(
        "SELECT created, item::TEXT AS item FROM diverge.logs
          WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index = $3 AND type = $4::TEXT::diverge.log_type
            AND NOT EXISTS (
                SELECT 1 FROM diverge.logs AS after
                 WHERE after.owner = $1 AND after.owner_type = $2::TEXT::diverge.log_owner_type AND after.index = $3 + 1
            )",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(signed(last))
    .bind(item.kind)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(false);
    };
    let kept = restored(item.kind, row.try_get("item")?).map_err(Error::Json)?;
    let mut latest = B::Entry::read(last, row.try_get("created")?, kept);
    let new = restored(item.kind, &item.text).map_err(Error::Json)?;
    if !repeats(&latest, &new) {
        return Ok(false);
    }
    // Rule 3.
    if latest.counted_at() == Some(created) {
        return Ok(true);
    }
    latest.count(1, created);
    let written = sqlx::query(
        "WITH free AS MATERIALIZED (
             SELECT index FROM diverge.logs
              WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index = $3
                FOR UPDATE SKIP LOCKED
         )
         UPDATE diverge.logs SET item = $4::TEXT::JSON, latest = $5
          WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index = (SELECT index FROM free)",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(signed(last))
    .bind(stored(latest.item()).map_err(Error::Json)?.to_string())
    .bind(created)
    .execute(&mut *conn)
    .await?;
    Ok(written.rows_affected() > 0)
}
