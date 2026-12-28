//! A list of exposures, held to what a list may be.

use diverge_sdk::civilization::expose::Expose;
use diverge_sdk::provider::endpoints::expose::path;
use sqlx::PgConnection;

use super::wanted::entries;
use crate::containers::ToolKey;
use crate::store;

/// The key of the lock a transaction takes before it judges
/// [`conflicts`]: one for every exposure of the civilization's, held until
/// the transaction ends.
const LOCK: i64 = 0x6578_706f_7365;

/// Why `entries` is not a list of exposures a template or a tool may
/// name, in a sentence, or `None` where it is. The rules:
///
/// 1. **A path named is a path.** One
///    [`path::valid`] states: not empty, of letters, digits, `-`,
///    `.`, `_` and `~`, and neither `.` nor `..`.
/// 2. **A provider named is on record**, its row held shared in the
///    caller's transaction: a delete of it
///    waits, and then finds the record naming it.
/// 3. **No two alike**: rule 7 of
///    [`expose`](diverge_sdk::civilization::expose). Two entries are alike
///    where they are at the same path — both name it, or both name
///    none through the same door — and their providers may be the
///    same: both name the same one, or either names none.
pub async fn check(conn: &mut PgConnection, entries: &[Expose]) -> Result<Option<String>, store::Error> {
    for (index, entry) in entries.iter().enumerate() {
        // Rule 1.
        if let Some(named) = &entry.path
            && !path::valid(named)
        {
            return Ok(Some(format!("`{named}` is not a path an exposure may have")));
        }
        // Rule 2.
        if let Some(provider) = &entry.provider
            && !store::providers::share(conn, provider).await?
        {
            return Ok(Some(format!("no provider is known as {provider}")));
        }
        // Rule 3.
        let alike = entries[..index].iter().any(|earlier| {
            (earlier.provider == entry.provider || earlier.provider.is_none() || entry.provider.is_none())
                && match (&earlier.path, &entry.path) {
                    (Some(one), Some(other)) => one == other,
                    (None, None) => earlier.door == entry.door,
                    _ => false,
                }
        });
        if alike {
            return Ok(Some("two of the exposures are alike: the same path, or the same door with no path, on the same provider or on any".to_string()));
        }
    }
    Ok(None)
}

/// Why what `conn`'s transaction wrote may not stand beside the
/// exposures there are, in a sentence, or `None` where it may:
/// rule 8 of [`expose`](diverge_sdk::civilization::expose). The rules:
///
/// 1. **One at a time.** A lock of the transaction's is taken first,
///    and held until it ends: of two changes that would conflict, the
///    second waits for the first, and then reads what it wrote.
/// 2. **Among what is exposed.** Every entry of every tool on
///    record, as [`entries`] reads them on `conn`: a tool the
///    transaction made is counted, and one it removed is not.
///    A tool nothing has is removed, and holds no place, so an agent
///    whose registration leaves one tool and declares another at the
///    same place is not refused.
/// 3. **Alike.** Two entries are at the same place where their paths
///    are the same and their providers may be: both name the same
///    one, or either names none — an entry naming none is opened on
///    any. A path left unnamed is a hash of the tool and the door,
///    and is no other tool's.
/// 4. **Only what changed is judged.** A pair neither of whose tools
///    is among `changed` is not this transaction's to refuse.
pub async fn conflicts(conn: &mut PgConnection, changed: &[ToolKey]) -> Result<Option<String>, store::Error> {
    // Rule 1.
    sqlx::query("SELECT pg_advisory_xact_lock($1)").bind(LOCK).execute(&mut *conn).await?;
    // Rule 2.
    let all = entries(conn).await?;
    for (index, one) in all.iter().enumerate() {
        for other in &all[index + 1..] {
            // Rule 4.
            if !changed.contains(&one.tool) && !changed.contains(&other.tool) {
                continue;
            }
            // Rule 3.
            if one.path == other.path && (one.named.is_none() || other.named.is_none() || one.named == other.named) {
                return Ok(Some(format!("the path `{}` is exposed already, on the same provider or on any: no two exposures of the civilization's are at one place", one.path)));
            }
        }
    }
    Ok(None)
}
