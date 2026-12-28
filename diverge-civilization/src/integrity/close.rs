//! A run a log still holds deployed, closed.

use std::collections::BTreeMap;

use diverge_sdk::civilization::lifecycle::{Provider, Reason, Undeployed};
use diverge_sdk::shared::Identity;
use futures_util::TryStreamExt as _;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{AssertSqlSafe, PgConnection, Row as _};

use super::Error;
use crate::containers::lifecycle::{Ask, RunBook};
use crate::logs;

/// The kinds of item that say where a run stands.
const KINDS: [&str; 11] = [
    "deployed",
    "active",
    "inactive",
    "call",
    "call_result",
    "call_error",
    "call_interrupted",
    "read",
    "read_result",
    "read_error",
    "read_interrupted",
];

/// A run that was closed here: where it was deployed, and whether its
/// log held it working.
#[derive(Debug)]
pub struct Closed {
    /// The provider its `deployed` named.
    pub provider: Identity,
    /// Whether an `active` stood unanswered.
    pub active: bool,
}

/// Every log of the books `B` that stands deployed, of an owner in
/// `records`: the owner, and the index of the `deployed` that stands.
/// That is the latest of the log's `deployed` and `undeployed` being a
/// `deployed`; a log with neither stands undeployed.
pub async fn standing<B: RunBook>(conn: &mut PgConnection, records: &str) -> Result<Vec<(i64, i32)>, Error> {
    Ok(sqlx::query_as(AssertSqlSafe(format!(
        "SELECT record.id, latest.index
           FROM {records} AS record
          CROSS JOIN LATERAL (
              SELECT kept.index, kept.type FROM diverge.logs AS kept
               WHERE kept.owner = record.id AND kept.owner_type = $1::TEXT::diverge.log_owner_type
                 AND kept.type IN ('deployed', 'undeployed')
               ORDER BY kept.index DESC LIMIT 1
          ) AS latest
          WHERE latest.type = 'deployed'"
    )))
    .bind(B::OWNER_TYPE)
    .fetch_all(&mut *conn)
    .await?)
}

/// The run `book`'s log holds deployed since the entry numbered
/// `deployed`, closed, on the caller's transaction.
///
/// The civilization holds where a log stands in memory, and a civilization just
/// started holds every log undeployed without reading it: so a run
/// whose civilization died is one no later run would ever close. Where the
/// run stands is read here from its log, from its `deployed` on, by
/// each item's kind:
///
/// - `deployed`: its `identity` is the provider.
/// - `active` or `inactive`, the last of either: whether the run was
///   working.
/// - `call` or `read`: an ask, open until an answer names its index:
///   `call_result`, `call_error` or `call_interrupted` by their `call`,
///   and `read_result`, `read_error` or `read_interrupted` by their
///   `read`.
///
/// Then what the run's own end keeps is kept, in its order — rule 4
/// of [`lifecycle`](crate::containers::lifecycle): every open ask
/// answered interrupted, in the order asked, where the book keeps
/// asks; `inactive`, where the run was working; `undeployed`, with
/// the provider, the reason [`Reason::CivilizationDied`], and `interrupted`
/// true exactly where the run was working. The items are the book's
/// own, made by its [`RunBook`], so a log closed here reads as one
/// closed by its run.
///
/// An agent's log keeps no asks: a structured decision asked and not
/// answered has no interrupted item, and is left as it is.
pub async fn close<B: RunBook>(conn: &mut PgConnection, book: B, deployed: i32) -> Result<Closed, Error> {
    let mut provider = None;
    let mut active = false;
    let mut open = BTreeMap::new();
    {
        let mut rows = sqlx::query(
            "SELECT index, type::TEXT AS type, item FROM diverge.logs
              WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type AND index >= $3 AND type = ANY($4::TEXT[]::diverge.log_type[])
              ORDER BY index",
        )
        .bind(book.owner())
        .bind(B::OWNER_TYPE)
        .bind(deployed)
        .bind(KINDS.as_slice())
        .fetch(&mut *conn);
        while let Some(row) = rows.try_next().await? {
            let index = u64::try_from(row.try_get::<i32, _>("index")?).unwrap_or(0);
            let kind: String = row.try_get("type")?;
            match kind.as_str() {
                "active" => active = true,
                "inactive" => active = false,
                "call" => {
                    open.insert(index, Ask::Call);
                }
                "read" => {
                    open.insert(index, Ask::Read);
                }
                other => {
                    let Json(item): Json<Value> = row.try_get("item")?;
                    if other == "deployed" {
                        provider = item.get("identity").cloned().and_then(|identity| serde_json::from_value::<Identity>(identity).ok());
                    } else {
                        let ask = if other.starts_with("call") { "call" } else { "read" };
                        if let Some(ask) = item.get(ask).and_then(Value::as_u64) {
                            open.remove(&ask);
                        }
                    }
                }
            }
        }
    }
    let Some(provider) = provider else {
        return Err(Error::Deployed { owner_type: B::OWNER_TYPE, owner: book.owner() });
    };
    for (index, ask) in open {
        if let Some(item) = B::interrupted(index, ask) {
            logs::append(conn, book, item).await?;
        }
    }
    if active {
        logs::append(conn, book, B::inactive()).await?;
    }
    let undeployed = Undeployed {
        provider: Provider { identity: provider.clone() },
        reason: Some(Reason::CivilizationDied),
        interrupted: active,
    };
    logs::append(conn, book, B::undeployed(undeployed)).await?;
    Ok(Closed { provider, active })
}
