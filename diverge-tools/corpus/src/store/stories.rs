//! The story ledger, on the corpus: a story is an entry, its state is a
//! determination of kind `story.state`, and a claim is a receipt carrying
//! who holds it and until when.
//!
//! Three rules make it a ledger rather than a table of statuses:
//!
//! - **State is never in the entry.** A transition appends a receipt and
//!   leaves the story at its revision, so an edit cannot move a story and a
//!   move cannot manufacture a revision.
//! - **The machine is data.** Which action exists from which state, and the
//!   role it takes, is `story_transition`. A transition the table does not
//!   have is refused before anything is written.
//! - **One winner.** A claim locks the determination row; a second claimant
//!   is refused by name, and a queue pull uses `skip locked` so it never
//!   waits on a claim in progress.
//!
//! A story that has never been transitioned has no determination and is
//! `proposed`: that is the genesis reading, not a row invented to stand for
//! it. Placement — a host, a device, a gpu — is deliberately absent: it is
//! the daemon's fact, not the story's.

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::postgres::Postgres;
use sqlx::{PgPool, QueryBuilder, Row as _};

use crate::arguments::Arguments;
use crate::failure::Failure;
use crate::store::entries::{receipt_payload, urn_domain};
use crate::store::{chain, hex};

/// The question a story's state answers.
pub const KIND: &str = "story.state";

/// The state of a story no receipt has spoken about.
pub const GENESIS: &str = "proposed";

/// How many requeues a story takes before the next act is `Dead-letter`.
pub const CYCLE_CAP: i64 = 3;

/// The action that is only ever a claim. It is in the machine's table so
/// `claim` can look up its role and its next state, but `transition` does
/// not take it: an Assign that is not a claim leaves `claimed_by` empty,
/// and a story assigned to nobody can be neither claimed nor started.
fn claim_only(action: &str) -> bool {
    action == "Assign"
}

/// The lease a claim records where the caller names none: long enough for
/// a run, short enough that a conductor looks again.
pub const LEASE_SECONDS: i64 = 2700;

/// A story at its head.
#[derive(Debug, Clone, Serialize)]
pub struct Story {
    pub urn: String,
    pub state: String,
    pub attempt: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lease_until: Option<String>,
    pub at: DateTime<Utc>,
    pub seq: i64,
    pub frontmatter: Value,
}

/// What a transition answered.
#[derive(Debug, Clone, Serialize)]
pub struct Applied {
    pub subject: String,
    pub action: String,
    pub state: String,
    pub seq: i64,
    pub hash: String,
}

/// What a claim answered.
#[derive(Debug, Clone, Serialize)]
pub struct Claimed {
    pub subject: String,
    pub claimant: String,
    pub lease_until: String,
    pub seq: i64,
    pub hash: String,
}

/// What a list is asked for.
#[derive(Debug, Clone, Default)]
pub struct List {
    pub state: Option<String>,
    pub project: Option<String>,
    pub ward: Option<String>,
    pub lane: Option<String>,
    pub limit: i64,
    pub cursor: Option<String>,
}

/// At most `limit` stories, newest state first, and a cursor for the next
/// page where there is one. State is read from the determination's head —
/// or `proposed` where there is none — never from a copy in the entry.
pub async fn list(pool: &PgPool, domain: &str, filter: &List) -> Result<(Vec<Story>, Option<String>), Failure> {
    let limit = filter.limit.clamp(1, 200);
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        "select e.urn, e.head_seq, r.frontmatter, coalesce(sr.verdict, ",
    );
    builder.push_bind(GENESIS.to_string());
    builder.push(
        ") as state, sr.desired, coalesce(sr.at, e.updated_at) as at, coalesce(d.head_seq, 0) as state_seq
         from entries e
         join revisions r on r.urn = e.urn and r.seq = e.head_seq
         left join determinations d on d.domain = ",
    );
    builder.push_bind(domain.to_string());
    builder.push(" and d.subject = e.urn and d.kind = ");
    builder.push_bind(KIND.to_string());
    builder.push(" left join receipts sr on sr.determination_id = d.id and sr.seq = d.head_seq where e.domain = ");
    builder.push_bind(domain.to_string());
    if let Some(state) = &filter.state {
        builder.push(" and coalesce(sr.verdict, ");
        builder.push_bind(GENESIS.to_string());
        builder.push(") = ");
        builder.push_bind(state.clone());
    }
    let mut frontmatter = serde_json::Map::new();
    for (key, value) in [("project", &filter.project), ("ward", &filter.ward), ("lane", &filter.lane)] {
        if let Some(value) = value {
            frontmatter.insert(key.to_string(), Value::String(value.clone()));
        }
    }
    if !frontmatter.is_empty() {
        builder.push(" and r.frontmatter @> ");
        builder.push_bind(Value::Object(frontmatter));
    }
    if let Some(cursor) = &filter.cursor {
        let (at, urn) = read_cursor(cursor)?;
        builder.push(" and (coalesce(sr.at, e.updated_at), e.urn) < (");
        builder.push_bind(at);
        builder.push(", ");
        builder.push_bind(urn);
        builder.push(")");
    }
    builder.push(" order by coalesce(sr.at, e.updated_at) desc, e.urn desc limit ");
    builder.push_bind(limit + 1);
    let rows = builder.build().fetch_all(pool).await?;
    let more = rows.len() as i64 > limit;
    let mut stories = Vec::new();
    for row in rows.into_iter().take(limit as usize) {
        let desired: Option<Value> = row.try_get("desired")?;
        let desired = desired.unwrap_or_else(|| json!({}));
        stories.push(Story {
            urn: row.try_get("urn")?,
            state: row.try_get("state")?,
            attempt: desired.get("attempt").and_then(Value::as_i64).unwrap_or(0),
            claimed_by: desired.get("claimed_by").and_then(Value::as_str).map(str::to_string),
            lease_until: desired.get("lease_until").and_then(Value::as_str).map(str::to_string),
            at: row.try_get("at")?,
            seq: row.try_get("head_seq")?,
            frontmatter: row.try_get("frontmatter")?,
        });
    }
    let next = match (more, stories.last()) {
        (true, Some(last)) => Some(format!("{}|{}", last.at.to_rfc3339(), last.urn)),
        _ => None,
    };
    Ok((stories, next))
}

/// A cursor as `list` wrote it: the state's time, then the urn.
fn read_cursor(cursor: &str) -> Result<(DateTime<Utc>, String), Failure> {
    let (at, urn) = cursor.split_once('|').ok_or_else(|| Failure::Parameters("the cursor is not one this tool wrote".to_string()))?;
    let at = DateTime::parse_from_rfc3339(at)
        .map_err(|error| Failure::Parameters(format!("the cursor's time is not RFC 3339: {error}")))?
        .with_timezone(&Utc);
    if urn.is_empty() {
        return Err(Failure::Parameters("the cursor names no urn".to_string()));
    }
    Ok((at, urn.to_string()))
}

/// One row of the machine, as the table holds it.
struct Door {
    to_state: String,
    actor_role: String,
}

/// The determination's head, locked where the caller wants to move it.
struct Head {
    id: i64,
    subject: String,
    seq: i64,
    hash: Vec<u8>,
}

/// The entry's urn is this corpus's, and the entry is here.
async fn the_story(tx: &mut sqlx::Transaction<'_, Postgres>, arguments: &Arguments, urn: &str) -> Result<Head, Failure> {
    if urn_domain(urn, &arguments.collection) != Some(arguments.domain.as_str()) {
        return Err(Failure::Parameters(format!("{urn} is not an entry of this corpus: its urns read {}", arguments.urn_form())));
    }
    if sqlx::query("select 1 from entries where urn = $1 and domain = $2")
        .bind(urn)
        .bind(&arguments.domain)
        .fetch_optional(&mut **tx)
        .await?
        .is_none()
    {
        return Err(Failure::NoEntry(format!("entry {urn}")));
    }
    sqlx::query("insert into determinations (domain, subject, kind) values ($1, $2, $3) on conflict (domain, subject, kind) do nothing")
        .bind(&arguments.domain)
        .bind(urn)
        .bind(KIND)
        .execute(&mut **tx)
        .await?;
    let row = sqlx::query("select id, head_seq, head_hash from determinations where domain = $1 and subject = $2 and kind = $3 for update")
        .bind(&arguments.domain)
        .bind(urn)
        .bind(KIND)
        .fetch_one(&mut **tx)
        .await?;
    Ok(Head { id: row.try_get("id")?, subject: urn.to_string(), seq: row.try_get("head_seq")?, hash: row.try_get("head_hash")? })
}

/// The state the head speaks, or genesis where no receipt does.
async fn state_of(tx: &mut sqlx::Transaction<'_, Postgres>, head: &Head) -> Result<(String, Value), Failure> {
    if head.seq == 0 {
        return Ok((GENESIS.to_string(), json!({})));
    }
    let row = sqlx::query("select verdict, desired from receipts where determination_id = $1 and seq = $2")
        .bind(head.id)
        .bind(head.seq)
        .fetch_one(&mut **tx)
        .await?;
    Ok((row.try_get("verdict")?, row.try_get("desired")?))
}

/// Append a state receipt, chained to the head it moves.
async fn push(tx: &mut sqlx::Transaction<'_, Postgres>, head: &Head, verdict: &str, basis: &str, desired: &Value, who: &str) -> Result<(i64, String), Failure> {
    // A state receipt carries no clock column: the lease a claim records is
    // in `desired`, which is hashed like the rest of the answer.
    let content_hash = chain(&head.hash, &receipt_payload(verdict, basis, false, Some(who), None, None, desired));
    let seq = head.seq + 1;
    sqlx::query(
        "insert into receipts (determination_id, seq, verdict, basis, provisional, desired, approved_by, prev_hash, content_hash)
         values ($1, $2, $3, $4, false, $5, $6, $7, $8)",
    )
    .bind(head.id)
    .bind(seq)
    .bind(verdict)
    .bind(basis)
    .bind(desired)
    .bind(who)
    .bind(&head.hash)
    .bind(&content_hash)
    .execute(&mut **tx)
    .await?;
    sqlx::query("update determinations set head_seq = $2, head_hash = $3 where id = $1")
        .bind(head.id)
        .bind(seq)
        .bind(&content_hash)
        .execute(&mut **tx)
        .await?;
    Ok((seq, hex(&content_hash)))
}

/// The role a transition takes, and where it goes; refused where the
/// machine has no such door from the state the story stands in.
async fn door(tx: &mut sqlx::Transaction<'_, Postgres>, from_state: &str, action: &str) -> Result<Door, Failure> {
    let row = sqlx::query("select to_state, actor_role from story_transition where from_state = $1 and action = $2")
        .bind(from_state)
        .bind(action)
        .fetch_optional(&mut **tx)
        .await?;
    let row = row.ok_or_else(|| Failure::Parameters(format!("{action:?} is not a transition from {from_state}: the machine has no such door")))?;
    Ok(Door { to_state: row.try_get("to_state")?, actor_role: row.try_get("actor_role")? })
}

/// The caller takes the role the door names, or the act is not theirs.
fn take(arguments: &Arguments, door: &Door, who: &str) -> Result<(), Failure> {
    if !arguments.names_roles() {
        return Err(Failure::Forbidden(format!("{} names no roles, so no caller takes {}: the corpus says who may", arguments.domain, door.actor_role)));
    }
    if !arguments.holds(&door.actor_role, who) {
        return Err(Failure::Forbidden(format!("{who} does not hold {}: {} is {}-only in this corpus", door.actor_role, door.to_state, door.actor_role)));
    }
    Ok(())
}

/// Move a story: the row is locked, the door is looked up, the role is
/// checked against the arguments, and the receipt is appended — one
/// transaction, so a refusal leaves nothing behind.
pub async fn transition(pool: &PgPool, arguments: &Arguments, urn: &str, action: &str, who: &str, reason: Option<&str>) -> Result<Applied, Failure> {
    if claim_only(action) {
        return Err(Failure::Parameters(format!("{action} is a claim: `claim` takes a ready story and records who holds it, so a transition never assigns")));
    }
    let mut tx = pool.begin().await?;
    let head = the_story(&mut tx, arguments, urn).await?;
    let (from_state, prior) = state_of(&mut tx, &head).await?;
    let door = door(&mut tx, &from_state, action).await?;
    take(arguments, &door, who)?;
    let mut attempt = prior.get("attempt").and_then(Value::as_i64).unwrap_or(0);
    let mut desired = json!({
        "state": door.to_state,
        "action": action,
        "actor": who,
        "attempt": attempt,
        "at": Utc::now().to_rfc3339(),
        "claimed_by": if matches!(action, "Start" | "Submit for Review") { prior.get("claimed_by").cloned().unwrap_or(Value::Null) } else { Value::Null },
    });
    if action == "Requeue" {
        let cycles: i64 = sqlx::query("select count(*) from receipts where determination_id = $1 and desired->>'action' = 'Requeue'")
            .bind(head.id)
            .fetch_one(&mut *tx)
            .await?
            .try_get(0)?;
        if cycles >= CYCLE_CAP {
            return Err(Failure::Parameters(format!("{urn} has been requeued {cycles} times (cap {CYCLE_CAP}); Dead-letter is the act, not another requeue")));
        }
        attempt += 1;
        desired["attempt"] = json!(attempt);
        desired["cycle"] = json!(cycles + 1);
    }
    if let Some(reason) = reason {
        desired["reason"] = json!(reason);
    }
    let (seq, hash) = push(&mut tx, &head, &door.to_state, "transition", &desired, who).await?;
    tx.commit().await?;
    Ok(Applied { subject: urn.to_string(), action: action.to_string(), state: door.to_state, seq, hash })
}

/// Claim a story: one winner, by the row lock. With a urn the claim is of
/// that story; without one it is of the head of the ready queue, taken
/// with `skip locked` so a pull never waits on a claim in progress.
///
/// The state, not the clock, is what excludes: a story in `assigned` is
/// refused whoever asks, and the refusal names the holder and the lease. A
/// lease that has passed is the conductor's signal to `Requeue` — the
/// reaping act — which counts against the cycle cap like any other.
pub async fn claim(pool: &PgPool, arguments: &Arguments, urn: Option<&str>, lease_seconds: i64, who: &str) -> Result<Option<Claimed>, Failure> {
    let mut tx = pool.begin().await?;
    let head = match urn {
        Some(urn) => {
            let head = the_story(&mut tx, arguments, urn).await?;
            if head.seq == 0 {
                return Err(Failure::Parameters(format!("{urn} has never been made ready: there is nothing to claim")));
            }
            head
        }
        None => {
            let row = sqlx::query(
                "select d.id, d.subject, d.head_seq, d.head_hash from determinations d
                 join receipts r on r.determination_id = d.id and r.seq = d.head_seq
                 where d.domain = $1 and d.kind = $2 and r.verdict = 'ready'
                 order by r.at, d.subject limit 1 for update of d skip locked",
            )
            .bind(&arguments.domain)
            .bind(KIND)
            .fetch_optional(&mut *tx)
            .await?;
            match row {
                Some(row) => Head {
                    id: row.try_get("id")?,
                    subject: row.try_get("subject")?,
                    seq: row.try_get("head_seq")?,
                    hash: row.try_get("head_hash")?,
                },
                None => return Ok(None),
            }
        }
    };
    let (state, prior) = state_of(&mut tx, &head).await?;
    let door = door(&mut tx, "ready", "Assign").await?;
    take(arguments, &door, who)?;
    if state != "ready" {
        let holder = prior.get("claimed_by").and_then(Value::as_str);
        let until = prior.get("lease_until").and_then(Value::as_str);
        return Err(Failure::Parameters(match (holder, until) {
            (Some(holder), Some(until)) => format!("the story is {state}, held by {holder} until {until}: a live claim is not taken twice, and a lease that has passed is the conductor's Requeue, not a second claim"),
            _ => format!("the story is {state}, not ready: only a ready story is claimed"),
        }));
    }
    let now = Utc::now();
    let lease_until = (now + Duration::seconds(lease_seconds)).to_rfc3339();
    let desired = json!({
        "state": "assigned",
        "action": "Assign",
        "actor": who,
        "claimed_by": who,
        "claimed_at": now.to_rfc3339(),
        "lease_until": lease_until,
        "attempt": prior.get("attempt").and_then(Value::as_i64).unwrap_or(0),
        "at": now.to_rfc3339(),
    });
    let (seq, hash) = push(&mut tx, &head, "assigned", "claim", &desired, who).await?;
    tx.commit().await?;
    Ok(Some(Claimed { subject: head.subject, claimant: who.to_string(), lease_until, seq, hash }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments() -> Arguments {
        let arguments: Arguments = serde_json::from_value(json!({
            "domain": "task",
            "collection": "tm",
            "admit_callers": ["agent:*"],
            "roles": { "conductor": ["agent:conductor#*"], "worker": ["agent:worker#*"], "auditor": ["agent:auditor#*"] }
        }))
        .expect("the arguments decode");
        arguments.checked().expect("they are a corpus's");
        arguments
    }

    /// A claim is `Assign`, and `Assign` is the conductor's: the door and
    /// the authority are looked up, never assumed.
    #[test]
    fn a_claim_takes_the_role_the_door_names() {
        let arguments = arguments();
        let door = Door { to_state: "assigned".to_string(), actor_role: "conductor".to_string() };
        assert!(take(&arguments, &door, "agent:conductor#2").is_ok());
        let refused = take(&arguments, &door, "agent:worker#2").expect_err("a worker does not claim");
        assert!(refused.to_string().contains("does not hold conductor"), "{refused}");
    }

    /// A corpus that names no role takes no transition, and says so,
    /// rather than treating an unstated authority as everyone's.
    #[test]
    fn a_corpus_with_no_roles_takes_no_transition() {
        let arguments: Arguments = serde_json::from_value(json!({ "domain": "research" })).expect("the arguments decode");
        let door = Door { to_state: "ready".to_string(), actor_role: "conductor".to_string() };
        let refused = take(&arguments, &door, "agent:anyone#0").expect_err("no roles, no transition");
        assert!(refused.to_string().contains("names no roles"), "{refused}");
    }

    /// `Assign` is the claim's action, not a transition's: the machine's
    /// table names it so the claim can look up its role, and `transition`
    /// refuses it so no story is ever assigned to nobody.
    #[test]
    fn an_assign_is_a_claim_and_not_a_transition() {
        assert!(claim_only("Assign"));
        for action in ["Mark Ready", "Start", "Submit for Review", "Approve", "Requeue", "Dead-letter"] {
            assert!(!claim_only(action), "{action} is a transition");
        }
    }

    /// A cursor is the tool's own: a string without both halves is
    /// refused rather than read as an empty page.
    #[test]
    fn a_cursor_that_is_not_one_is_refused() {
        assert!(read_cursor("2026-12-02T00:00:00Z|urn:tm:task:sm-101").is_ok());
        assert!(read_cursor("2026-12-02T00:00:00Z").is_err());
        assert!(read_cursor("2026-12-02T00:00:00Z|").is_err());
        assert!(read_cursor("yesterday|urn:tm:task:sm-101").is_err());
    }
}
