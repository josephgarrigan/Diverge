//! Entries and determinations: admitting one, reading it back,
//! appending a receipt.
//!
//! Every write is one transaction: an entry's head, its new revision
//! and the admission that let it in are kept or undone together, and so
//! are a determination's head and its receipt.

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
}

/// A determination at its head, with its receipts.
#[derive(Debug, Clone, Serialize)]
pub struct Determination {
    pub subject: String,
    pub kind: String,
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

/// The bytes a receipt hashes over.
fn receipt_payload(verdict: &str, basis: &str, provisional: bool, approved_by: Option<&str>, desired: &Value) -> String {
    canonical(&serde_json::json!({
        "verdict": verdict,
        "basis": basis,
        "provisional": provisional,
        "approved_by": approved_by,
        "desired": desired,
    }))
}

/// The domain a urn is of: the segment after the scheme and the
/// collection, `urn:kb:<domain>:<name>`.
fn urn_domain(urn: &str) -> Option<&str> {
    let mut segments = urn.split(':');
    match (segments.next(), segments.next(), segments.next()) {
        (Some("urn"), Some(_), Some(domain)) if !domain.is_empty() => Some(domain),
        _ => None,
    }
}

/// Admit `body` under `urn`, in the corpus's domain, under the rule that
/// let it in. Bytes that are the head's already append nothing, and a
/// urn of another domain is refused: an entry is of the corpus or it is
/// not.
pub async fn admit(pool: &PgPool, domain: &str, urn: &str, body: &str, frontmatter: &Value, admitted_by: &str) -> Result<Admitted, Failure> {
    match urn_domain(urn) {
        Some(of) if of == domain => {}
        Some(of) => return Err(Failure::Parameters(format!("the entry {urn} is of {of}: this corpus keeps {domain}"))),
        None => return Err(Failure::Parameters(format!("the entry {urn} is not a urn of the form urn:<collection>:<domain>:<name>"))),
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

/// What a caller may append a receipt with. Nothing here is decided by
/// the tool: a receipt that is not provisional names the person who
/// approved it, and a provisional one carries the clocks it lapses on.
#[derive(Debug, Clone)]
pub struct Append {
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
/// or undone together, and the receipt links to the one before it.
pub async fn determine(pool: &PgPool, append: &Append) -> Result<Appended, Failure> {
    if append.provisional && append.expires_at.is_none() {
        return Err(Failure::Parameters("a provisional receipt lapses: it needs expires_at".to_string()));
    }
    if !append.provisional && append.approved_by.is_none() {
        return Err(Failure::Parameters("a receipt that is not provisional names who approved it".to_string()));
    }
    let mut transaction = pool.begin().await?;
    sqlx::query("insert into determinations (subject, kind) values ($1, $2) on conflict (subject, kind) do nothing")
        .bind(&append.subject)
        .bind(&append.kind)
        .execute(&mut *transaction)
        .await?;
    let head = sqlx::query("select id, head_seq, head_hash from determinations where subject = $1 and kind = $2 for update")
        .bind(&append.subject)
        .bind(&append.kind)
        .fetch_one(&mut *transaction)
        .await?;
    let determination_id: i64 = head.try_get("id")?;
    let head_seq: i64 = head.try_get("head_seq")?;
    let head_hash: Vec<u8> = head.try_get("head_hash")?;
    let content_hash = chain(&head_hash, &receipt_payload(&append.verdict, &append.basis, append.provisional, append.approved_by.as_deref(), &append.desired));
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
    .execute(&mut *transaction)
    .await?;
    sqlx::query("update determinations set head_seq = $2, head_hash = $3 where id = $1")
        .bind(determination_id)
        .bind(seq)
        .bind(&content_hash)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(Appended { subject: append.subject.clone(), kind: append.kind.clone(), seq, verdict: append.verdict.clone(), hash: hex(&content_hash) })
}

/// The determination at its head, with every receipt, oldest first.
pub async fn determination(pool: &PgPool, subject: &str, kind: &str) -> Result<Determination, Failure> {
    let row = sqlx::query(
        "select d.subject, d.kind, d.head_seq, r.verdict, r.basis, r.provisional, r.approved_by, r.expires_at
         from determinations d join receipts r on r.determination_id = d.id and r.seq = d.head_seq
         where d.subject = $1 and d.kind = $2",
    )
    .bind(subject)
    .bind(kind)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| Failure::NoEntry(format!("determination for {subject} ({kind})")))?;
    let receipts = sqlx::query(
        "select r.seq, r.verdict, r.basis, r.provisional, r.approved_by, r.content_hash, r.at
         from receipts r join determinations d on d.id = r.determination_id
         where d.subject = $1 and d.kind = $2 order by r.seq",
    )
    .bind(subject)
    .bind(kind)
    .fetch_all(pool)
    .await?;
    Ok(Determination {
        subject: row.try_get("subject")?,
        kind: row.try_get("kind")?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The domain is the urn's own segment, so a urn of another domain
    /// is visible before anything is written.
    #[test]
    fn a_urns_domain_is_its_third_segment() {
        assert_eq!(urn_domain("urn:kb:research:hello-01"), Some("research"));
        assert_eq!(urn_domain("urn:kb:specs:sec-pki-01"), Some("specs"));
        assert_eq!(urn_domain("urn:kb::nameless"), None);
        assert_eq!(urn_domain("kb:research:hello"), None);
        assert_eq!(urn_domain("urn:kb"), None);
    }

    /// The payload a revision hashes over does not depend on the order
    /// the frontmatter's keys arrived in.
    #[test]
    fn a_revisions_payload_is_canonical() {
        let one = revision_payload("hello", &json!({ "b": 1, "a": 2 }));
        let two = revision_payload("hello", &json!({ "a": 2, "b": 1 }));
        assert_eq!(one, two);
    }

    /// A receipt's payload binds the verdict, the basis, who approved it
    /// and what was asked for: none of them can change without the hash
    /// changing.
    #[test]
    fn a_receipts_payload_binds_what_it_says() {
        let base = receipt_payload("deny", "review", false, Some("captain"), &json!({ "middleware": "deny-ip" }));
        assert_ne!(base, receipt_payload("allow", "review", false, Some("captain"), &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "expiry", false, Some("captain"), &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", true, Some("captain"), &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", false, Some("someone"), &json!({ "middleware": "deny-ip" })));
        assert_ne!(base, receipt_payload("deny", "review", false, Some("captain"), &json!({})));
    }
}
