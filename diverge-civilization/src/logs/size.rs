//! How much disk logs take up.

use sqlx::PgConnection;

use super::Error;

/// How many bytes the database keeps for every log together: the entries,
/// their indexes, what of an entry is stored apart from it, and the space
/// deleted entries left, which later ones fill.
pub async fn size(conn: &mut PgConnection) -> Result<u64, Error> {
    let bytes: i64 = sqlx::query_scalar("SELECT pg_total_relation_size('diverge.logs')").fetch_one(&mut *conn).await?;
    Ok(u64::try_from(bytes).unwrap_or(0))
}

/// How many bytes the entries of `logs` take up, each log its
/// [`owner`](super::Book::owner) and its
/// [`OWNER_TYPE`](super::Book::OWNER_TYPE). The rules:
///
/// 1. **As stored.** An entry is its place in its page, its columns, and
///    its item, which is counted compressed where it is compressed and
///    wherever it is stored: no item is read for it.
/// 2. **The entries alone.** An index and the space a deleted entry left
///    are nobody's.
/// 3. **One named twice is one**, and none named is `0`.
/// 4. **At one moment**: one statement.
pub async fn size_of(conn: &mut PgConnection, logs: &[(i64, &'static str)]) -> Result<u64, Error> {
    let (owners, types): (Vec<i64>, Vec<&'static str>) = logs.iter().copied().unzip();
    // Each log is looked up by itself, by the primary key: a join is
    // planned from what is known of the table, and may read all of it.
    // The `4` is the entry's pointer in its page; the row of the other
    // columns, with one more for the item, has the header an entry has.
    let bytes: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM((
             SELECT SUM(4 + pg_column_size(ROW(kept.index, kept.created, kept.owner, kept.owner_type, kept.type, kept.answers, kept.joins, kept.latest, NULL)) + pg_column_size(kept.item))
               FROM diverge.logs AS kept
              WHERE kept.owner = named.owner AND kept.owner_type = named.owner_type
         )), 0)::BIGINT
           FROM (SELECT DISTINCT owner, owner_type::diverge.log_owner_type AS owner_type FROM UNNEST($1::BIGINT[], $2::TEXT[]) AS given (owner, owner_type)) AS named",
    )
    .bind(owners)
    .bind(types)
    .fetch_one(&mut *conn)
    .await?;
    Ok(u64::try_from(bytes).unwrap_or(0))
}
