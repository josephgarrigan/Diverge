//! The logs whose owner is gone, removed.

use sqlx::PgConnection;

use crate::store::Error;

/// Every log whose owner is no row of the table it names, removed
/// whole. A delete commits its transaction and then removes the log, so
/// a death between the two leaves the log.
///
/// The owners are found one from the last, each by one look into the
/// primary key, and not by reading every entry there is.
pub async fn orphans(conn: &mut PgConnection) -> Result<(), Error> {
    sqlx::query(
        "WITH RECURSIVE owners (owner, owner_type) AS (
             (SELECT owner, owner_type FROM diverge.logs ORDER BY owner, owner_type LIMIT 1)
             UNION ALL
             SELECT later.owner, later.owner_type
               FROM owners
              CROSS JOIN LATERAL (
                  SELECT kept.owner, kept.owner_type FROM diverge.logs AS kept
                   WHERE (kept.owner, kept.owner_type) > (owners.owner, owners.owner_type)
                   ORDER BY kept.owner, kept.owner_type LIMIT 1
              ) AS later
         )
         DELETE FROM diverge.logs AS log USING owners
          WHERE log.owner = owners.owner AND log.owner_type = owners.owner_type
            AND NOT CASE owners.owner_type
                WHEN 'agent' THEN EXISTS (SELECT 1 FROM diverge.agents AS record WHERE record.id = owners.owner)
                WHEN 'tool' THEN EXISTS (SELECT 1 FROM diverge.tools AS record WHERE record.id = owners.owner)
                WHEN 'account' THEN EXISTS (SELECT 1 FROM diverge.accounts AS record WHERE record.id = owners.owner)
            END",
    )
    .execute(&mut *conn)
    .await?;
    Ok(())
}
