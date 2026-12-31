//! Reading a log: its last number, and a span of it a page at a time.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, PgConnection, Row as _};

use super::{Book, Entry, Error, Filter, last_number, restored, signed, unsigned};
use crate::store::{AgentId, Store};

/// How many items one [`page`] holds at most.
const PAGE: u8 = 64;

/// The last number `book`'s log has given: see [`last_number`]. `0` for
/// a log never appended to.
pub async fn count<B: Book>(store: &Store, book: B) -> Result<u64, Error> {
    let mut conn = store.logs().await?;
    count_on(&mut conn, book).await
}

/// [`count`], on the caller's connection.
pub async fn count_on<B: Book>(conn: &mut PgConnection, book: B) -> Result<u64, Error> {
    let last: i32 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT {}", last_number::<B>())))
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .fetch_one(&mut *conn)
        .await?;
    Ok(unsigned(last))
}

/// [`count`] of each of `agents`' logs, in one statement: an agent
/// that is on record no more is not in it.
pub async fn counts(store: &Store, agents: &[AgentId]) -> Result<HashMap<AgentId, u64>, Error> {
    if agents.is_empty() {
        return Ok(HashMap::new());
    }
    let owners: Vec<i64> = agents.iter().map(|agent| agent.0).collect();
    let mut conn = store.logs().await?;
    // The latest of each looked up by itself: grouping would read every
    // entry of every log.
    let rows: Vec<(i64, i32)> = sqlx::query_as(
        "SELECT record.id, GREATEST(record.logs_index, (SELECT MAX(kept.index) FROM diverge.logs AS kept WHERE kept.owner = record.id AND kept.owner_type = 'agent'))
           FROM diverge.agents AS record WHERE record.id = ANY($1)",
    )
    .bind(owners)
    .fetch_all(&mut *conn)
    .await?;
    Ok(rows.into_iter().map(|(owner, last)| (AgentId(owner), unsigned(last))).collect())
}

/// One page of a log: see [`page`].
#[derive(Debug)]
pub struct Page<E> {
    /// The last number the log had given: its latest item's, deleted
    /// since or not.
    pub length: u64,
    /// The entry read again.
    pub again: Option<E>,
    /// The items, in order.
    pub items: Vec<E>,
    /// Where the next page begins: one past everything looked at.
    pub next: u64,
    /// Whether more of the span may be left, from `next` on.
    pub more: bool,
}

/// The items of `book`'s log numbered `from` through `to`, inclusive,
/// that `filter` lets through, in order — [`PAGE`] of them at most —
/// with the log's length, and the entry numbered `again`, where there
/// is one, read again whatever the filter says. The rules:
///
/// 1. **One moment.** All three are one statement's, so no append and
///    no count falls between them: an entry read again with any entry
///    after it is as it will stay. See [`Again`](super::Again).
/// 2. **Clipped to the log.** A span past its end is what there is, and
///    an empty span is nothing.
/// 3. **`again` is before `from`.** One that is not is no entry sent
///    already, and is read as any item of the span.
/// 4. **A full page may have more after it**, and `next` is past its
///    last item. One that is not full is the last, and `next` is past
///    the span or the log, whichever ends first.
/// 5. **No connection is held** once it answers: a reader sends a page
///    to a client that may be slow, and then asks for the next.
pub async fn page<B: Book>(store: &Store, book: B, again: Option<u64>, from: u64, to: u64, filter: &Filter) -> Result<Page<B::Entry>, Error> {
    let from = from.max(1);
    let rows = {
        let mut conn = store.logs().await?;
        sqlx::query(AssertSqlSafe(format!(
            "SELECT log.length, entry.index, entry.created, entry.type::TEXT AS type, entry.item::TEXT AS item
               FROM (SELECT {} AS length) AS log
               LEFT JOIN (
                   (SELECT index, created, type, item FROM diverge.logs
                     WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index = $3 AND index < $4)
                   UNION ALL
                   (SELECT index, created, type, item FROM diverge.logs
                     WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index BETWEEN $4 AND $5
                       AND ($6::TEXT[] IS NULL OR type = ANY($6::TEXT[]::diverge.log_type[]))
                       AND ($7::TEXT[] IS NULL OR type <> ALL($7::TEXT[]::diverge.log_type[]))
                       AND ($8::TIMESTAMPTZ IS NULL OR created >= $8)
                       AND ($9::TIMESTAMPTZ IS NULL OR created <= $9)
                     ORDER BY index LIMIT $10)
               ) AS entry ON TRUE
              ORDER BY entry.index",
            last_number::<B>(),
        )))
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .bind(again.map(signed))
        .bind(signed(from))
        .bind(signed(to))
        .bind(filter.include.clone())
        .bind(filter.exclude.clone())
        .bind(filter.created_from)
        .bind(filter.created_to)
        .bind(i64::from(PAGE))
        .fetch_all(&mut *conn)
        .await?
    };
    let mut page = Page { length: 0, again: None, items: Vec::new(), next: from, more: false };
    for row in &rows {
        page.length = unsigned(row.try_get("length")?);
        // An empty log, or nothing let through: the length alone.
        let Some(index) = row.try_get::<Option<i32>, _>("index")?.map(unsigned) else {
            continue;
        };
        let created: DateTime<Utc> = row.try_get("created")?;
        let item = restored(row.try_get("type")?, row.try_get("item")?).map_err(Error::Json)?;
        let entry = B::Entry::read(index, created, item);
        // Rule 3.
        if index < from {
            page.again = Some(entry);
        } else {
            page.items.push(entry);
        }
    }
    // Rule 4.
    page.more = page.items.len() == usize::from(PAGE);
    page.next = match page.items.last() {
        Some(last) if page.more => last.logs_index() + 1,
        _ => from.max(to.min(page.length) + 1),
    };
    Ok(page)
}

/// Where a read of the last `last` items begins: the `logs_index` of
/// the `last`-th item `filter` lets through, counted backwards from
/// `to`, among those numbered `from` through `to`. The rules:
///
/// 1. **Fewer than `last` let through**: the oldest of them, so a read
///    from it sends every one there is.
/// 2. **None let through**, and a `last` of `0`: one past `to`, which
///    the caller has clipped to the log. A read from there sends nothing
///    of what was looked at.
pub async fn last<B: Book>(store: &Store, book: B, from: u64, to: u64, last: u64, filter: &Filter) -> Result<u64, Error> {
    let mut conn = store.logs().await?;
    let start: Option<i32> = sqlx::query_scalar(
        "SELECT MIN(index) FROM (
             SELECT index FROM diverge.logs
              WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index BETWEEN $3 AND $4
                AND ($5::TEXT[] IS NULL OR type = ANY($5::TEXT[]::diverge.log_type[]))
                AND ($6::TEXT[] IS NULL OR type <> ALL($6::TEXT[]::diverge.log_type[]))
                AND ($7::TIMESTAMPTZ IS NULL OR created >= $7)
                AND ($8::TIMESTAMPTZ IS NULL OR created <= $8)
              ORDER BY index DESC LIMIT $9
         ) AS latest",
    )
    .bind(book.owner())
    .bind(B::OWNER_TYPE)
    .bind(signed(from))
    .bind(signed(to))
    .bind(filter.include.clone())
    .bind(filter.exclude.clone())
    .bind(filter.created_from)
    .bind(filter.created_to)
    .bind(i64::try_from(last).unwrap_or(i64::MAX))
    .fetch_one(&mut *conn)
    .await?;
    Ok(start.map_or(to + 1, unsigned))
}
