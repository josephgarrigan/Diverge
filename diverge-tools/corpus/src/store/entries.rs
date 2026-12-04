//! Entries and determinations: admitting one, reading it back,
//! appending a receipt.
//!
//! Every write is one transaction: an entry's head, its new revision
//! and the admission that let it in are kept or undone together, and so
//! are a determination's head and its receipt.
//!
//! A chain is verified by recomputing it from genesis, never by trusting
//! the head a row stores about itself: [`walk`] is that walk, and
//! [`verify`] runs it over every entry and every determination.

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use sqlx::{PgPool, Row as _};

use crate::failure::Failure;
use crate::store::{canonical, chain, hex};

/// What admitting an entry answered.
#[derive(Debug, Clone, Serialize)]
pub struct Admitted {
    /// The entry's urn.
    pub urn: String,
    /// Where the entry now stands: the revision just admitted, or the
    /// head it already had when the bytes were the same.
    pub seq: i64,
    /// The head's hash, as hex.
    pub hash: String,
    /// Whether the bytes were the head's already, so nothing was
    /// appended.
    pub unchanged: bool,
}

/// One revision, as a read shows it.
#[derive(Debug, Clone, Serialize)]
pub struct Revision {
    pub seq: i64,
    pub body: String,
    pub frontmatter: Value,
    pub hash: String,
    pub previous: String,
    pub admitted_by: String,
    pub at: DateTime<Utc>,
}

/// An entry at its head.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub urn: String,
    pub domain: String,
    pub status: String,
    pub seq: i64,
    pub body: String,
    pub frontmatter: Value,
    pub hash: String,
    pub admitted_by: String,
    pub at: DateTime<Utc>,
}

/// What appending a receipt answered.
#[derive(Debug, Clone, Serialize)]
pub struct Appended {
    pub subject: String,
    pub kind: String,
    pub seq: i64,
    pub verdict: String,
    pub hash: String,
    /// Whether the head already said this, so nothing was appended.
    pub unchanged: bool,
}

/// A determination at its head, with its receipts.
#[derive(Debug, Clone, Serialize)]
pub struct Determination {
    pub subject: String,
    pub kind: String,
    pub domain: String,
    pub seq: i64,
    pub verdict: String,
    pub basis: String,
    pub provisional: bool,
    pub approved_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    pub receipts: Vec<Receipt>,
}

/// One receipt, as a read shows it.
#[derive(Debug, Clone, Serialize)]
pub struct Receipt {
    pub seq: i64,
    pub verdict: String,
    pub basis: String,
    pub provisional: bool,
    pub approved_by: Option<String>,
    pub hash: String,
    pub at: DateTime<Utc>,
}

/// The bytes a revision hashes over.
fn revision_payload(body: &str, frontmatter: &Value) -> String {
    canonical(&serde_json::json!({ "body": body, "frontmatter": frontmatter }))
}

/// The bytes a receipt hashes over: the answer, its basis, whether it acts
/// before review, who gave it, what was asked for, and the clocks. The
/// clocks are in here because a written expiry that is not hashed can be
/// moved in Postgres and no chain would notice; with them, `verify` does.
/// Shared with the story ledger, so a receipt is one grammar however it
/// was appended.
pub(crate) fn receipt_payload(
    verdict: &str,
    basis: &str,
    provisional: bool,
    approved_by: Option<&str>,
    expires_at: Option<DateTime<Utc>>,
    review_by: Option<DateTime<Utc>>,
    desired: &Value,
) -> String {
    canonical(&serde_json::json!({
        "verdict": verdict,
        "basis": basis,
        "provisional": provisional,
        "approved_by": approved_by,
        "expires_at": expires_at.map(|at| at.to_rfc3339()),
        "review_by": review_by.map(|at| at.to_rfc3339()),
        "desired": desired,
    }))
}

/// The domain a urn is of — `urn:<collection>:<domain>:<name>`, and only
/// that collection. The collection is the corpus's too: a urn of another
/// collection is another corpus's, however its domain reads.
pub(crate) fn urn_domain<'a>(urn: &'a str, collection: &str) -> Option<&'a str> {
    let mut segments = urn.split(':');
    let (scheme, found, domain, name) = (segments.next(), segments.next(), segments.next(), segments.next());
    // Four segments and no fifth: `urn:kb:research:note` is a urn, and
    // `urn:kb:research:note:extra` is something else wearing its prefix.
    if segments.next().is_some() {
        return None;
    }
    match (scheme, found, domain, name) {
        (Some("urn"), Some(found), Some(domain), Some(name)) if found == collection && !domain.is_empty() && !name.is_empty() => Some(domain),
        _ => None,
    }
}

/// Admit `body` under `urn`, in the corpus's domain, under the rule that
/// let it in. Bytes that are the head's already append nothing, and a
/// urn of another domain or collection is refused: an entry is of the
/// corpus or it is not.
pub async fn admit(pool: &PgPool, domain: &str, collection: &str, urn: &str, body: &str, frontmatter: &Value, admitted_by: &str) -> Result<Admitted, Failure> {
    match urn_domain(urn, collection) {
        Some(of) if of == domain => {}
        Some(of) => return Err(Failure::Parameters(format!("the entry {urn} is of {of}: this corpus keeps {domain}"))),
        None => return Err(Failure::Parameters(format!("the entry {urn} is not a urn of the form urn:{collection}:<domain>:<name>"))),
    }
    let mut transaction = pool.begin().await?;
    sqlx::query("insert into entries (urn, domain) values ($1, $2) on conflict (urn) do nothing")
        .bind(urn)
        .bind(domain)
        .execute(&mut *transaction)
        .await?;
    let head = sqlx::query("select domain, head_seq, head_hash from entries where urn = $1 for update")
        .bind(urn)
        .fetch_one(&mut *transaction)
        .await?;
    let kept_domain: String = head.try_get("domain")?;
    if kept_domain != domain {
        return Err(Failure::Parameters(format!("the entry {urn} belongs to the corpus of {kept_domain}, not {domain}")));
    }
    let head_seq: i64 = head.try_get("head_seq")?;
    let head_hash: Vec<u8> = head.try_get("head_hash")?;
    if head_seq > 0 {
        let at_head = sqlx::query("select body, frontmatter from revisions where urn = $1 and seq = $2")
            .bind(urn)
            .bind(head_seq)
            .fetch_one(&mut *transaction)
            .await?;
        let kept_body: String = at_head.try_get("body")?;
        let kept_frontmatter: Value = at_head.try_get("frontmatter")?;
        if kept_body == body && &kept_frontmatter == frontmatter {
            transaction.commit().await?;
            return Ok(Admitted { urn: urn.to_string(), seq: head_seq, hash: hex(&head_hash), unchanged: true });
        }
    }
    let content_hash = chain(&head_hash, &revision_payload(body, frontmatter));
    let seq = head_seq + 1;
    sqlx::query(
        "insert into revisions (urn, seq, body, frontmatter, prev_hash, content_hash, admitted_by)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(urn)
    .bind(seq)
    .bind(body)
    .bind(frontmatter)
    .bind(&head_hash)
    .bind(&content_hash)
    .bind(admitted_by)
    .execute(&mut *transaction)
    .await?;
    sqlx::query(
        "insert into admissions (urn, seq, rule_id, rule_version, verdict, reason, evidence_hash)
         values ($1, $2, 'admit-entry', 1, 'admit', 'the bytes are a revision of this entry', $3)",
    )
    .bind(urn)
    .bind(seq)
    .bind(&content_hash)
    .execute(&mut *transaction)
    .await?;
    sqlx::query("update entries set head_seq = $2, head_hash = $3, updated_at = now() where urn = $1")
        .bind(urn)
        .bind(seq)
        .bind(&content_hash)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Admitted { urn: urn.to_string(), seq, hash: hex(&content_hash), unchanged: false })
}

/// The entry at its head.
pub async fn entry(pool: &PgPool, urn: &str) -> Result<Entry, Failure> {
    let row = sqlx::query(
        "select e.urn, e.domain, e.status, e.head_seq, e.head_hash, r.body, r.frontmatter, r.admitted_by, r.at
         from entries e join revisions r on r.urn = e.urn and r.seq = e.head_seq
         where e.urn = $1",
    )
    .bind(urn)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| Failure::NoEntry(format!("entry {urn}")))?;
    Ok(Entry {
        urn: row.try_get("urn")?,
        domain: row.try_get("domain")?,
        status: row.try_get("status")?,
        seq: row.try_get("head_seq")?,
        body: row.try_get("body")?,
        frontmatter: row.try_get("frontmatter")?,
        hash: hex(&row.try_get::<Vec<u8>, _>("head_hash")?),
        admitted_by: row.try_get("admitted_by")?,
        at: row.try_get("at")?,
    })
}

/// At most `limit` of the entry's revisions, newest first.
pub async fn revisions(pool: &PgPool, urn: &str, limit: i64) -> Result<Vec<Revision>, Failure> {
    if sqlx::query("select 1 from entries where urn = $1").bind(urn).fetch_optional(pool).await?.is_none() {
        return Err(Failure::NoEntry(format!("entry {urn}")));
    }
    let rows = sqlx::query(
        "select seq, body, frontmatter, content_hash, prev_hash, admitted_by, at
         from revisions where urn = $1 order by seq desc limit $2",
    )
    .bind(urn)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|row| {
            Ok(Revision {
                seq: row.try_get("seq")?,
                body: row.try_get("body")?,
                frontmatter: row.try_get("frontmatter")?,
                hash: hex(&row.try_get::<Vec<u8>, _>("content_hash")?),
                previous: hex(&row.try_get::<Vec<u8>, _>("prev_hash")?),
                admitted_by: row.try_get("admitted_by")?,
                at: row.try_get("at")?,
            })
        })
        .collect()
}

/// What a caller may append a receipt with. A provisional receipt names
/// the clocks it lapses on; one that is not names the person who
/// approved it, except a lapse, which is the clock speaking.
#[derive(Debug, Clone)]
pub struct Append {
    pub domain: String,
    pub subject: String,
    pub kind: String,
    pub verdict: String,
    pub basis: String,
    pub provisional: bool,
    pub desired: Value,
    pub review_by: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,
}

/// Append a receipt: the determination's head and the receipt are kept
/// or undone together, and the receipt links to the one before it. An
/// answer the head already gives — the same answer, same basis, same
/// clocks, same desired state — is not appended twice; a renewal, a
/// clearance or a new desired state is a new receipt.
pub async fn determine(pool: &PgPool, append: &Append) -> Result<Appended, Failure> {
    checked(append)?;
    let mut transaction = pool.begin().await?;
    let appended = append_locked(&mut transaction, append).await?;
    transaction.commit().await?;
    Ok(appended)
}

/// What a receipt must be before a transaction is opened.
fn checked(append: &Append) -> Result<(), Failure> {
    // A story's state is written by `transition` and `claim`, which lock the
    // row and check the machine and the role. `determine` is a different
    // door, so it does not open onto that state at all.
    if append.kind.trim() == crate::store::stories::KIND {
        return Err(Failure::Parameters(format!(
            "{} is written by transition and claim, never by determine: a state change is a locked act",
            append.kind
        )));
    }
    if append.provisional && append.expires_at.is_none() {
        return Err(Failure::Parameters("a provisional receipt lapses: it needs expires_at".to_string()));
    }
    if !append.provisional && append.basis != "expiry" && append.approved_by.is_none() {
        return Err(Failure::Parameters("a receipt that is not provisional names who approved it".to_string()));
    }
    Ok(())
}

/// Append inside a transaction the caller owns and will commit: the row is
/// locked before its head is read, so two writers cannot both append the
/// same seq.
async fn append_locked(transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>, append: &Append) -> Result<Appended, Failure> {
    sqlx::query(
        "insert into determinations (domain, subject, kind) values ($1, $2, $3)
         on conflict (domain, subject, kind) do nothing",
    )
    .bind(&append.domain)
    .bind(&append.subject)
    .bind(&append.kind)
    .execute(&mut **transaction)
    .await?;
    let head = sqlx::query(
        "select id, head_seq, head_hash from determinations where domain = $1 and subject = $2 and kind = $3 for update",
    )
    .bind(&append.domain)
    .bind(&append.subject)
    .bind(&append.kind)
    .fetch_one(&mut **transaction)
    .await?;
    let determination_id: i64 = head.try_get("id")?;
    let head_seq: i64 = head.try_get("head_seq")?;
    let head_hash: Vec<u8> = head.try_get("head_hash")?;
    // The same answer, again, is not a second receipt: it is the head's.
    // The clocks are part of the answer — renewing an allow is a new receipt,
    // not a no-op that silently leaves the old clock in place.
    if head_seq > 0 {
        let at_head = sqlx::query("select verdict, basis, provisional, desired, expires_at, review_by from receipts where determination_id = $1 and seq = $2")
            .bind(determination_id)
            .bind(head_seq)
            .fetch_one(&mut **transaction)
            .await?;
        let kept_verdict: String = at_head.try_get("verdict")?;
        let kept_basis: String = at_head.try_get("basis")?;
        let kept_provisional: bool = at_head.try_get("provisional")?;
        let kept_desired: Value = at_head.try_get("desired")?;
        let kept_expires: Option<DateTime<Utc>> = at_head.try_get("expires_at")?;
        let kept_review: Option<DateTime<Utc>> = at_head.try_get("review_by")?;
        if kept_verdict == append.verdict
            && kept_basis == append.basis
            && kept_provisional == append.provisional
            && kept_expires == append.expires_at
            && kept_review == append.review_by
            && kept_desired == append.desired
        {
            return Ok(Appended {
                subject: append.subject.clone(),
                kind: append.kind.clone(),
                seq: head_seq,
                verdict: kept_verdict,
                hash: hex(&head_hash),
                unchanged: true,
            });
        }
    }
    let content_hash = chain(
        &head_hash,
        &receipt_payload(&append.verdict, &append.basis, append.provisional, append.approved_by.as_deref(), append.expires_at, append.review_by, &append.desired),
    );
    let seq = head_seq + 1;
    sqlx::query(
        "insert into receipts (determination_id, seq, verdict, basis, provisional, desired, review_by, expires_at, approved_by, prev_hash, content_hash)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
    )
    .bind(determination_id)
    .bind(seq)
    .bind(&append.verdict)
    .bind(&append.basis)
    .bind(append.provisional)
    .bind(&append.desired)
    .bind(append.review_by)
    .bind(append.expires_at)
    .bind(append.approved_by.as_deref())
    .bind(&head_hash)
    .bind(&content_hash)
    .execute(&mut **transaction)
    .await?;
    sqlx::query("update determinations set head_seq = $2, head_hash = $3 where id = $1")
        .bind(determination_id)
        .bind(seq)
        .bind(&content_hash)
        .execute(&mut **transaction)
        .await?;
    Ok(Appended { subject: append.subject.clone(), kind: append.kind.clone(), seq, verdict: append.verdict.clone(), hash: hex(&content_hash), unchanged: false })
}

/// A lapse: an allow whose clock has passed stands no longer. The answer
/// that stands again is the most recent one whose own clock has not, and
/// where there is none, `escalate` — the corpus stops allowing rather
/// than deciding against. The lapse is a receipt like any other, by the
/// clock (`basis: expiry`) and with no person's name on it.
///
/// The determination is locked before its clock is read, so two readers
/// that both see an expired allow cannot both append the lapse: the
/// second waits, then finds the head already moved.
async fn lapse_expired(pool: &PgPool, domain: &str, subject: &str, kind: &str) -> Result<Option<Appended>, Failure> {
    let mut transaction = pool.begin().await?;
    let head = sqlx::query(
        "select d.id, d.head_seq, r.verdict, r.expires_at from determinations d
         join receipts r on r.determination_id = d.id and r.seq = d.head_seq
         where d.domain = $1 and d.subject = $2 and d.kind = $3
         for update of d",
    )
    .bind(domain)
    .bind(subject)
    .bind(kind)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(head) = head else { return Ok(None) };
    let verdict: String = head.try_get("verdict")?;
    // An allow whose clock has passed lapses; an allow without one stands
    // until another receipt, as `determine` says.
    let expires_at: Option<DateTime<Utc>> = head.try_get("expires_at")?;
    match (verdict.as_str(), expires_at) {
        ("allow", Some(at)) if at <= Utc::now() => {}
        _ => return Ok(None),
    }
    let determination_id: i64 = head.try_get("id")?;
    let head_seq: i64 = head.try_get("head_seq")?;
    let prior = sqlx::query(
        "select verdict, desired from receipts
         where determination_id = $1 and seq < $2 and basis <> 'expiry'
           and (expires_at is null or expires_at > now())
         order by seq desc limit 1",
    )
    .bind(determination_id)
    .bind(head_seq)
    .fetch_optional(&mut *transaction)
    .await?;
    let (verdict, desired) = match prior {
        Some(row) => (row.try_get::<String, _>("verdict")?, row.try_get::<Value, _>("desired")?),
        None => ("escalate".to_string(), serde_json::json!({})),
    };
    let lapsed = append_locked(
        &mut transaction,
        &Append {
            domain: domain.to_string(),
            subject: subject.to_string(),
            kind: kind.to_string(),
            verdict,
            basis: "expiry".to_string(),
            provisional: false,
            desired,
            review_by: None,
            expires_at: None,
            approved_by: None,
        },
    )
    .await?;
    transaction.commit().await?;
    Ok(Some(lapsed))
}

/// The determination at its head, with every receipt, oldest first. An
/// allow whose clock has passed lapses here, on read, so a stale allow
/// cannot stand because nobody asked.
pub async fn determination(pool: &PgPool, domain: &str, subject: &str, kind: &str) -> Result<Determination, Failure> {
    lapse_expired(pool, domain, subject, kind).await?;
    let row = sqlx::query(
        "select d.subject, d.kind, d.domain, d.head_seq, r.verdict, r.basis, r.provisional, r.approved_by, r.expires_at
         from determinations d join receipts r on r.determination_id = d.id and r.seq = d.head_seq
         where d.domain = $1 and d.subject = $2 and d.kind = $3",
    )
    .bind(domain)
    .bind(subject)
    .bind(kind)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| Failure::NoEntry(format!("determination for {subject} ({kind}) in {domain}")))?;
    let receipts = sqlx::query(
        "select r.seq, r.verdict, r.basis, r.provisional, r.approved_by, r.content_hash, r.at
         from receipts r join determinations d on d.id = r.determination_id
         where d.domain = $1 and d.subject = $2 and d.kind = $3 order by r.seq",
    )
    .bind(domain)
    .bind(subject)
    .bind(kind)
    .fetch_all(pool)
    .await?;
    Ok(Determination {
        subject: row.try_get("subject")?,
        kind: row.try_get("kind")?,
        domain: row.try_get("domain")?,
        seq: row.try_get("head_seq")?,
        verdict: row.try_get("verdict")?,
        basis: row.try_get("basis")?,
        provisional: row.try_get("provisional")?,
        approved_by: row.try_get("approved_by")?,
        expires_at: row.try_get("expires_at")?,
        receipts: receipts
            .iter()
            .map(|receipt| {
                Ok(Receipt {
                    seq: receipt.try_get("seq")?,
                    verdict: receipt.try_get("verdict")?,
                    basis: receipt.try_get("basis")?,
                    provisional: receipt.try_get("provisional")?,
                    approved_by: receipt.try_get("approved_by")?,
                    hash: hex(&receipt.try_get::<Vec<u8>, _>("content_hash")?),
                    at: receipt.try_get("at")?,
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?,
    })
}

/// One row of a chain, as a verifier reads it: the bytes it hashes over,
/// what it says came before it, and the hash it says it has.
#[derive(Debug, Clone)]
pub struct Link {
    pub seq: i64,
    pub payload: String,
    pub previous: Vec<u8>,
    pub hash: Vec<u8>,
}

/// Walk a chain from genesis, recomputing every hash from the bytes
/// rather than trusting the one stored beside them: the recorded link
/// and the recorded hash are both checked, and the walk continues from
/// the bytes' own chain. `head` is what the record says the head is. The
/// answer is why it is not sound, and empty where it is.
pub fn walk(links: &[Link], head: Option<&[u8]>) -> Vec<String> {
    let mut breaks = Vec::new();
    let mut running: Vec<u8> = Vec::new();
    let mut expected_seq = 1;
    for link in links {
        if link.seq != expected_seq {
            breaks.push(format!("seq {}: the row after {} is numbered {}", expected_seq, expected_seq - 1, link.seq));
        }
        if link.previous != running {
            breaks.push(format!("seq {}: it links to {}, not to the hash of the rows before it, {}", link.seq, hex(&link.previous), hex(&running)));
        }
        let recomputed = chain(&running, &link.payload);
        if recomputed != link.hash {
            breaks.push(format!("seq {}: its bytes hash to {}, not to the {} recorded", link.seq, hex(&recomputed), hex(&link.hash)));
        }
        running = recomputed;
        expected_seq = link.seq + 1;
    }
    if let Some(head) = head {
        if running != head {
            breaks.push(format!("the head is recorded as {}, and the rows hash to {}", hex(head), hex(&running)));
        }
    }
    breaks
}

/// Verify every chain: each entry's revisions, each determination's
/// receipts, from genesis to the head the record names. Empty is sound.
pub async fn verify(pool: &PgPool) -> Result<Vec<String>, Failure> {
    let mut breaks = Vec::new();
    let entries = sqlx::query("select urn, head_seq, head_hash from entries order by urn").fetch_all(pool).await?;
    for entry in entries {
        let urn: String = entry.try_get("urn")?;
        let head_seq: i64 = entry.try_get("head_seq")?;
        let head_hash: Vec<u8> = entry.try_get("head_hash")?;
        let rows = sqlx::query("select seq, body, frontmatter, prev_hash, content_hash from revisions where urn = $1 order by seq")
            .bind(&urn)
            .fetch_all(pool)
            .await?;
        let links: Vec<Link> = rows
            .iter()
            .map(|row| {
                Ok(Link {
                    seq: row.try_get("seq")?,
                    payload: revision_payload(&row.try_get::<String, _>("body")?, &row.try_get::<Value, _>("frontmatter")?),
                    previous: row.try_get("prev_hash")?,
                    hash: row.try_get("content_hash")?,
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        if links.len() as i64 != head_seq {
            breaks.push(format!("{urn}: the head is seq {head_seq}, and there are {} revisions", links.len()));
        }
        breaks.extend(walk(&links, Some(&head_hash)).into_iter().map(|broken| format!("{urn}: {broken}")));
    }
    let determinations = sqlx::query("select id, domain, subject, kind, head_seq, head_hash from determinations order by id").fetch_all(pool).await?;
    for determination in determinations {
        let subject: String = determination.try_get("subject")?;
        let kind: String = determination.try_get("kind")?;
        let domain: String = determination.try_get("domain")?;
        let head_seq: i64 = determination.try_get("head_seq")?;
        let head_hash: Vec<u8> = determination.try_get("head_hash")?;
        let id: i64 = determination.try_get("id")?;
        let rows = sqlx::query(
            "select seq, verdict, basis, provisional, desired, approved_by, expires_at, review_by, prev_hash, content_hash
             from receipts where determination_id = $1 order by seq",
        )
        .bind(id)
        .fetch_all(pool)
        .await?;
        let links: Vec<Link> = rows
            .iter()
            .map(|row| {
                Ok(Link {
                    seq: row.try_get("seq")?,
                    payload: receipt_payload(
                        &row.try_get::<String, _>("verdict")?,
                        &row.try_get::<String, _>("basis")?,
                        row.try_get::<bool, _>("provisional")?,
                        row.try_get::<Option<String>, _>("approved_by")?.as_deref(),
                        row.try_get::<Option<DateTime<Utc>>, _>("expires_at")?,
                        row.try_get::<Option<DateTime<Utc>>, _>("review_by")?,
                        &row.try_get::<Value, _>("desired")?,
                    ),
                    previous: row.try_get("prev_hash")?,
                    hash: row.try_get("content_hash")?,
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()?;
        if links.len() as i64 != head_seq {
            breaks.push(format!("determination {subject} ({kind}) of {domain}: the head is seq {head_seq}, and there are {} receipts", links.len()));
        }
        breaks.extend(walk(&links, Some(&head_hash)).into_iter().map(|broken| format!("determination {subject} ({kind}) of {domain}: {broken}")));
    }
    Ok(breaks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn links(payloads: &[&str]) -> Vec<Link> {
        let mut previous: Vec<u8> = Vec::new();
        let mut out = Vec::new();
        for (index, payload) in payloads.iter().enumerate() {
            let hash = chain(&previous, payload);
            out.push(Link { seq: index as i64 + 1, payload: payload.to_string(), previous: previous.clone(), hash: hash.clone() });
            previous = hash;
        }
        out
    }

    /// The domain is the urn's own segment, and the collection is the
    /// corpus's: `urn:kb:<domain>:<name>`, and no other collection.
    #[test]
    fn a_urns_domain_is_its_third_segment() {
        assert_eq!(urn_domain("urn:kb:research:hello-01", "kb"), Some("research"));
        assert_eq!(urn_domain("urn:kb:specs:sec-pki-01", "kb"), Some("specs"));
        assert_eq!(urn_domain("urn:tm:task:sm-101", "tm"), Some("task"));
        assert_eq!(urn_domain("urn:kb::nameless", "kb"), None);
        assert_eq!(urn_domain("urn:kb:research:", "kb"), None, "a urn with no name is not one");
        assert_eq!(urn_domain("urn:hal:research:hello", "kb"), None, "another collection is another corpus's");
        assert_eq!(urn_domain("urn:tm:task:sm-101", "kb"), None, "and a corpus of kb keeps no tm urn");
        assert_eq!(urn_domain("kb:research:hello", "kb"), None);
        assert_eq!(urn_domain("urn:kb", "kb"), None);
        assert_eq!(urn_domain("urn:kb:research:note-01:extra", "kb"), None, "a fifth segment is not a urn");
    }

    /// The payload a revision hashes over does not depend on the order
    /// the frontmatter's keys arrived in.
    #[test]
    fn a_revisions_payload_is_canonical() {
        let one = revision_payload("hello", &json!({ "b": 1, "a": 2 }));
        let two = revision_payload("hello", &json!({ "a": 2, "b": 1 }));
        assert_eq!(one, two);
    }

    /// A story's state is refused at the store, whatever the caller was
    /// allowed to determine: `transition` and `claim` are the only doors.
    #[test]
    fn a_story_state_is_not_written_by_determine() {
        let append = Append {
            domain: "task".to_string(),
            subject: "urn:tm:task:sm-101".to_string(),
            kind: crate::store::stories::KIND.to_string(),
            verdict: "ready".to_string(),
            basis: "review".to_string(),
            provisional: false,
            desired: json!({}),
            review_by: None,
            expires_at: None,
            approved_by: Some("client:captain".to_string()),
        };
        let refused = checked(&append).expect_err("a story state is not determine's to write");
        assert!(refused.to_string().contains("never by determine"), "{refused}");
        let mut padded = append.clone();
        padded.kind = " story.state".to_string();
        assert!(checked(&padded).is_err(), "a padded story kind is the same kind");
        let mut other = append.clone();
        other.kind = "network.access".to_string();
        assert!(checked(&other).is_ok(), "another kind is determine's");
    }

    /// A receipt's payload binds the verdict, the basis, who approved it
    /// and what was asked for: none of them can change without the hash
    /// changing.
    #[test]
    fn a_receipts_payload_binds_what_it_says() {
        let expires: Option<DateTime<Utc>> = Some(DateTime::parse_from_rfc3339("2026-12-10T00:00:00Z").expect("a clock").with_timezone(&Utc));
        let review: Option<DateTime<Utc>> = Some(DateTime::parse_from_rfc3339("2026-12-03T00:00:00Z").expect("a clock").with_timezone(&Utc));
        let base = receipt_payload("deny", "review", false, Some("captain"), expires, review, &json!({ "middleware": "deny-ip" }));
        let same = receipt_payload("deny", "review", false, Some("captain"), expires, review, &json!({ "middleware": "deny-ip" }));
        assert_eq!(base, same, "the same receipt is the same bytes");
        assert_ne!(base, receipt_payload("allow", "review", false, Some("captain"), expires, review, &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "expiry", false, Some("captain"), expires, review, &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", true, Some("captain"), expires, review, &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", false, Some("someone"), expires, review, &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", false, Some("captain"), expires, review, &json!({})));
        // A clock is part of the answer: moving it is a different hash, so a
        // rewritten expiry in Postgres is caught by the walk.
        let later: Option<DateTime<Utc>> = Some(DateTime::parse_from_rfc3339("2027-01-01T00:00:00Z").expect("a clock").with_timezone(&Utc));
        let cleared: Option<DateTime<Utc>> = None;
        assert_ne!(base, receipt_payload("deny", "review", false, Some("captain"), later, review, &json!({ "middleware": "deny-ip" })), "a moved expiry is a different receipt");
        assert_ne!(base, receipt_payload("deny", "review", false, Some("captain"), cleared, review, &json!({ "middleware": "deny-ip" })), "clearing the clock is a different receipt");
        assert_ne!(base, receipt_payload("deny", "review", false, Some("captain"), expires, cleared, &json!({ "middleware": "deny-ip" })), "so is moving review_by");
    }

    /// A receipt's clocks are part of its hash, so a row whose expiry was
    /// moved in Postgres no longer recomputes: the walk — which is what
    /// `verify` runs — reports the row.
    #[test]
    fn a_moved_expiry_clock_is_caught_by_the_walk() {
        let at = |text: &str| Some(DateTime::parse_from_rfc3339(text).expect("a clock").with_timezone(&Utc));
        let written = receipt_payload("allow", "review", true, Some("captain"), at("2026-12-10T00:00:00Z"), None, &json!({}));
        let moved = receipt_payload("allow", "review", true, Some("captain"), at("2027-06-01T00:00:00Z"), None, &json!({}));
        let hash = chain(b"", &written);
        let sound = vec![Link { seq: 1, payload: written.clone(), previous: Vec::new(), hash: hash.clone() }];
        assert!(walk(&sound, Some(&hash)).is_empty(), "as written, the row recomputes");
        let tampered = vec![Link { seq: 1, payload: moved, previous: Vec::new(), hash }];
        let breaks = walk(&tampered, None);
        assert!(breaks.iter().any(|broken| broken.contains("its bytes hash to")), "a moved clock is a break: {breaks:?}");
    }

    /// A chain of rows that were written by appending is sound, and its
    /// head is the hash of its bytes.
    #[test]
    fn an_appended_chain_is_sound() {
        let chain = links(&["one", "two", "three"]);
        let head = chain.last().expect("a chain").hash.clone();
        assert!(walk(&chain, Some(&head)).is_empty(), "{:?}", walk(&chain, Some(&head)));
    }

    /// A row whose bytes were rewritten is caught even when its own
    /// stored hash and link still look right, because the walk recomputes
    /// from genesis.
    #[test]
    fn a_rewritten_row_is_caught() {
        let mut chain = links(&["one", "two", "three"]);
        chain[1].payload = "two, but not the two that was written".to_string();
        let head = chain[2].hash.clone();
        let breaks = walk(&chain, Some(&head));
        assert!(breaks.iter().any(|broken| broken.starts_with("seq 2: its bytes hash")), "{breaks:?}");
        assert!(breaks.iter().any(|broken| broken.starts_with("seq 3: it links to")), "{breaks:?}");
    }

    /// A row that names a predecessor it never had is caught on its own,
    /// and a head that is not the hash of the rows is caught too.
    #[test]
    fn a_broken_link_and_a_broken_head_are_caught() {
        let mut chain = links(&["one", "two"]);
        chain[1].previous = vec![7u8; 32];
        assert!(!walk(&chain, None).is_empty());
        let sound = links(&["one", "two"]);
        assert!(!walk(&sound, Some(&[9u8; 32])).is_empty(), "a head that is not the bytes' is a break");
    }

    /// A row missing from the middle is caught: the seq that follows does
    /// not follow the one before it.
    #[test]
    fn a_missing_row_is_caught() {
        let mut chain = links(&["one", "two", "three"]);
        chain.remove(1);
        let breaks = walk(&chain, None);
        assert!(breaks.iter().any(|broken| broken.contains("is numbered")), "{breaks:?}");
    }
}
