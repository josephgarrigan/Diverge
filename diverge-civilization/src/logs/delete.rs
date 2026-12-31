//! Deleting the oldest of several logs, by request.

use chrono::{DateTime, SubsecRound as _, Utc};
use sqlx::{AssertSqlSafe, PgConnection};

use super::{Book, Error, Reach, signed};

/// How far a delete goes: every limit holds.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The last `logs_index` to delete, inclusive, in each log.
    pub logs_index_to: Option<u64>,
    /// The latest time to delete, inclusive: an entry's `created`, and
    /// an error's `latest`.
    pub created_to: Option<DateTime<Utc>>,
    /// When the request was let through: what was kept from then on
    /// stays.
    pub before: DateTime<Utc>,
}

/// What a delete came to, of all its logs together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Deleted {
    /// How many entries went.
    pub count: u64,
    /// How many were within the limits and stayed: rules 3 and 4 of
    /// [`delete`].
    pub skipped: u64,
}

/// Delete the oldest entries of each of `books`' logs, as far as
/// `limits` go, on the caller's transaction, which makes it all of them
/// or none. The rules:
///
/// 1. **The destination is the first entry past a limit**, and nothing
///    from it on goes, whatever comes after: though a clock set back left
///    a later entry an earlier time. No limit passed, it is the log's
///    end.
/// 2. **An error is of the time it was last counted**, wherever a time
///    decides. Only the latest entry is ever counted again, so whatever
///    follows an error was kept after that time too.
/// 3. **It stops before the first entry that reaches further**: one that
///    may not be parted from an entry that is not among what goes, there
///    being none yet, or it being past where the delete stops. So it
///    stops at the latest place that no two such entries are on either
///    side of. What reaches how far is the book's [`Reach`]: a tool's
///    ask its finisher, all of an agent's block the block's last.
/// 4. **Everything before that goes, but for the start of a stretch whose
///    end does not**: an `active` with no `inactive` after it among what
///    goes, a `deployed` with no `undeployed`. A stretch has one end, and
///    the next begins after it, so at most one of each stays, and goes
///    with its end in a later delete.
/// 5. **Decided and done at one moment**, in one statement for each log.
///    What is appended meanwhile is not read, and stays; it could only
///    have let more go, since it finishes what waited for it or ends a
///    stretch, and never undoes either. So nobody who appends waits for a delete, and
///    no delete fails for what is appended.
/// 6. **But for an error counted again meanwhile**, which is no new
///    entry: its time is looked at once more as it is deleted, and past a
///    limit it stays. Nothing after it goes, there being nothing after
///    it at that moment. One counted later still finds it gone, and is
///    kept anew: see [`put`](super::put).
/// 7. **The number is kept.** The last number that went is put on the
///    owner's row, and is never lowered: see
///    [`last_number`](super::last_number). So are, on an agent's, the
///    last end of a stretch that went, and the highest id of a
///    structured decision: see [`last_ended`](super::last_ended) and
///    [`highest_decision`](super::highest_decision).
/// 8. **One delete at a time in a log**, by request or by its owner's
///    end: see [`lock`]. All the logs are locked before the first is
///    read.
/// 9. **The owners' rows last**, by their ids, once every entry is gone,
///    so that nobody who writes one waits for a long log to be deleted.
///
/// What waits to be written in a live log is not here to be deleted, and
/// one of them may have been written though it seemed to fail: deleted,
/// it would be written again. So the caller has each log
/// [flushed](super::Live::flush) first, once `before` is taken: then
/// all that was kept before it is written for certain, and what fails
/// after was kept after it, and stays.
///
/// A log in which nothing reaches further than itself and nothing is a
/// stretch, as a command log is, has nothing of rules 3 and 4, and skips
/// nothing.
pub async fn delete<B: Book>(conn: &mut PgConnection, books: &[B], limits: Limits) -> Result<Deleted, Error> {
    let mut books = books.to_vec();
    books.sort_unstable_by_key(|book| book.owner());
    books.dedup_by_key(|book| book.owner());
    // Rule 8.
    lock(conn, &books).await?;
    let mut deleted = Deleted::default();
    let mut taken = Vec::new();
    for book in books {
        // Rules 1 to 6. In `reached`, where the furthest reached so far
        // is the entry itself, all before it is whole.
        let (gone, last, held, ended, decision): (i64, Option<i32>, i64, Option<i32>, Option<i64>) = sqlx::query_as(AssertSqlSafe(format!(
            "WITH span AS MATERIALIZED (
                 SELECT index, type, answers FROM diverge.logs
                  WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
                    AND index < COALESCE(
                        (SELECT past.index FROM diverge.logs AS past
                          WHERE past.owner = $1 AND past.owner_type = $2::TEXT::diverge.log_owner_type
                            AND (past.index > $3 OR COALESCE(past.latest, past.created) > $4 OR COALESCE(past.latest, past.created) >= $5)
                          ORDER BY past.index LIMIT 1)::BIGINT,
                        2147483648)
             ),
             {}
             reached AS (
                 SELECT index, MAX(MAX(last)) OVER (ORDER BY index) AS furthest
                   FROM (SELECT index, index::BIGINT AS last FROM span
                         UNION ALL
                         SELECT index, last FROM reach WHERE index <= (SELECT MAX(index) FROM span)) AS each
                  GROUP BY index
             ),
             cut AS MATERIALIZED (SELECT MAX(index) AS last FROM reached WHERE furthest = index),
             ends AS MATERIALIZED (
                 SELECT COALESCE(MAX(index) FILTER (WHERE type = 'inactive'), 0) AS inactive,
                        COALESCE(MAX(index) FILTER (WHERE type = 'undeployed'), 0) AS undeployed
                   FROM span WHERE index <= (SELECT last FROM cut)
             ),
             gone AS (
                 DELETE FROM diverge.logs
                  WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type
                    AND index <= (SELECT last FROM cut)
                    AND NOT (type = 'active' AND index > (SELECT inactive FROM ends))
                    AND NOT (type = 'deployed' AND index > (SELECT undeployed FROM ends))
                    AND ($4::TIMESTAMPTZ IS NULL OR latest IS NULL OR latest <= $4)
                    AND (latest IS NULL OR latest < $5)
                 RETURNING index, type, joins
             )
             SELECT COUNT(*), MAX(index), (SELECT COUNT(*) FROM span),
                    MAX(index) FILTER (WHERE type IN ('inactive', 'undeployed')),
                    MAX(CASE WHEN type IN ('user_structured_decisions', 'structured_decisions_response') THEN joins::BIGINT END)
               FROM gone",
            B::REACH.sql(),
        )))
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .bind(limits.logs_index_to.map(signed))
        .bind(limits.created_to)
        // An entry's time is kept to the microsecond.
        .bind(limits.before.trunc_subsecs(6))
        .fetch_one(&mut *conn)
        .await?;
        deleted.count += u64::try_from(gone).unwrap_or(0);
        deleted.skipped += u64::try_from(held - gone).unwrap_or(0);
        if let Some(last) = last {
            taken.push((book, last, ended, decision));
        }
    }
    // Rules 7 and 9.
    for (book, last, ended, decision) in taken {
        sqlx::query(AssertSqlSafe(format!("UPDATE {} SET logs_index = GREATEST(logs_index, $2) WHERE id = $1", B::RECORDS)))
            .bind(book.owner())
            .bind(last)
            .execute(&mut *conn)
            .await?;
        if B::REACH == Reach::Blocks {
            // The greater of a number and null is the number.
            sqlx::query(AssertSqlSafe(format!(
                "UPDATE {} SET logs_ended = GREATEST(logs_ended, $2), logs_decision = GREATEST(logs_decision, $3) WHERE id = $1",
                B::RECORDS
            )))
            .bind(book.owner())
            .bind(ended)
            .bind(decision)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(deleted)
}

/// Have nobody else delete from `books`' logs until the caller's
/// transaction ends. Only a delete takes these locks, so it is all that
/// waits for one; and every delete takes its own in one order, so none
/// waits for another that waits for it.
pub(super) async fn lock<B: Book>(conn: &mut PgConnection, books: &[B]) -> Result<(), Error> {
    let owners: Vec<i64> = books.iter().map(|book| book.owner()).collect();
    sqlx::query(
        "SELECT pg_advisory_xact_lock(taken.key) FROM (
             SELECT DISTINCT hashtextextended('diverge.logs:' || $1 || ':' || owner, 0) AS key FROM UNNEST($2::BIGINT[]) AS owner
              ORDER BY key OFFSET 0
         ) AS taken",
    )
    .bind(B::OWNER_TYPE)
    .bind(owners)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
