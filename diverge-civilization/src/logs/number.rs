//! The last number a log has given.

use super::{Book, Error, unsigned};
use crate::store::{AgentId, Store};

/// The last number a log of the kind `B` has given, as SQL: the
/// `logs_index` of the latest entry it ever held, `0` for one that never
/// held any. The log's `owner` is the statement's `$1`, and its
/// `owner_type` the statement's `$2`. The rules:
///
/// 1. **The greater of two**: the number of the latest entry the log
///    holds, and the last number [`delete`](super::delete) took from it,
///    which is on the owner's own row and goes only with it. So a log
///    deleted whole goes on from where it was.
/// 2. **At one moment.** It is read within the statement that uses it,
///    and a delete commits the entries gone and the number raised
///    together: no statement sees the one without the other.
/// 3. **An owner on record no more** has given what its log holds.
pub fn last_number<B: Book>() -> String {
    format!(
        "COALESCE(GREATEST(
             (SELECT MAX(index) FROM diverge.logs WHERE owner = $1 AND owner_type = $2::TEXT::diverge.log_owner_type),
             (SELECT logs_index FROM {} WHERE id = $1)
         ), 0)",
        B::RECORDS
    )
}

/// The number of the last `inactive` or `undeployed` a delete took from
/// `agent`'s log; `0` where none was taken, or the agent is on record no
/// more. Read after the log, it tells of every delete the log was read
/// without the entries of: each commits the entries gone and this
/// together.
pub async fn last_ended(store: &Store, agent: AgentId) -> Result<u64, Error> {
    let mut conn = store.logs().await?;
    let ended: Option<i32> = sqlx::query_scalar("SELECT logs_ended FROM diverge.agents WHERE id = $1").bind(agent.0).fetch_optional(&mut *conn).await?;
    Ok(ended.map_or(0, unsigned))
}

/// The highest id of a structured decision, or of answers to one, that
/// `agent`'s log holds or, deleted, held; `None` where there never was
/// one. Read of both at one moment, as [`last_number`] is.
pub async fn highest_decision(store: &Store, agent: AgentId) -> Result<Option<u64>, Error> {
    let mut conn = store.logs().await?;
    let highest: Option<i64> = sqlx::query_scalar(
        "SELECT GREATEST(
             (SELECT MAX(joins::BIGINT) FROM diverge.logs
               WHERE owner = $1 AND owner_type = 'agent' AND type IN ('user_structured_decisions', 'structured_decisions_response')),
             (SELECT logs_decision FROM diverge.agents WHERE id = $1)
         )",
    )
    .bind(agent.0)
    .fetch_one(&mut *conn)
    .await?;
    Ok(highest.and_then(|id| u64::try_from(id).ok()))
}
