//! `determine`: append a receipt to a determination.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::arguments::Arguments;
use crate::corpus::State;
use crate::failure::Failure;
use crate::register;
use crate::store;
use crate::store::entries::Append;

/// The tool's name.
pub const NAME: &str = "determine";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Append a determination's answer: what may happen to a subject, and under whose name. The receipt \
is never edited and never removed; a later answer is a later receipt, and every one names the caller the daemon attested. \
A provisional answer lapses at `expires_at`, and an expired allow stands no longer.";

/// What `determine` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Parameters {
    /// What the determination is about, opaque but stable: an identity, an
    /// address, a urn.
    pub subject: String,
    /// Which question it answers: `write.gate`, `corpus.admission`.
    pub kind: String,
    /// The answer.
    pub verdict: Verdict,
    /// The state the enforcement point is asked to hold, in that platform's
    /// dialect. The corpus records it; it never applies it.
    #[serde(default)]
    pub desired: Value,
    /// Whether the answer acts ahead of review and lapses. Absent, false:
    /// the answer is a person's, and stands until another receipt.
    #[serde(default)]
    pub provisional: bool,
    /// When a person must look, RFC 3339. Absent, no reminder.
    #[serde(default)]
    pub review_by: Option<String>,
    /// When a provisional answer lapses, RFC 3339. A provisional answer
    /// needs one: an answer that acts before review does not act forever.
    #[serde(default)]
    pub expires_at: Option<String>,
}

/// The five answers a determination may hold.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Allow,
    Deny,
    Quarantine,
    Escalate,
    Shadow,
}

impl Verdict {
    /// The word the database keeps.
    fn as_str(self) -> &'static str {
        match self {
            Verdict::Allow => "allow",
            Verdict::Deny => "deny",
            Verdict::Quarantine => "quarantine",
            Verdict::Escalate => "escalate",
            Verdict::Shadow => "shadow",
        }
    }
}

/// A clock as a caller writes one.
fn clock(name: &str, value: Option<String>) -> Result<Option<DateTime<Utc>>, Failure> {
    match value {
        None => Ok(None),
        Some(text) => match DateTime::parse_from_rfc3339(&text) {
            Ok(at) => Ok(Some(at.with_timezone(&Utc))),
            Err(error) => Err(Failure::Parameters(format!("{name} is not an RFC 3339 time: {error}"))),
        },
    }
}

/// Append the receipt, under the caller's name.
pub async fn call(state: &State, who: &str, parameters: Parameters) -> Result<Value, Failure> {
    let arguments: &Arguments = register::registered().ok_or_else(|| Failure::Parameters("the corpus is not registered yet".to_string()))?;
    if !arguments.may_determine(who) {
        return Err(Failure::Forbidden(format!("{who} may read this corpus but not determine in it: the corpus names who may")));
    }
    if parameters.subject.trim().is_empty() {
        return Err(Failure::Parameters("the subject is empty: a determination is about something".to_string()));
    }
    if parameters.kind.trim().is_empty() {
        return Err(Failure::Parameters("the kind is empty: a determination answers one question".to_string()));
    }
    // A story's state is written by `transition` and `claim`, which lock the
    // row and check the machine and the role. This door does not open onto
    // it, and the store refuses it again behind this.
    if parameters.kind.trim() == store::stories::KIND {
        return Err(Failure::Parameters(format!("{} is written by transition and claim, never by determine: a state change is a locked act", parameters.kind)));
    }
    let desired = match parameters.desired {
        Value::Object(_) => parameters.desired,
        Value::Null => json!({}),
        _ => return Err(Failure::Parameters("the desired state is an object".to_string())),
    };
    let review_by = clock("review_by", parameters.review_by)?;
    let expires_at = clock("expires_at", parameters.expires_at)?;
    if parameters.provisional && matches!(parameters.verdict, Verdict::Allow) && expires_at.is_none() {
        return Err(Failure::Parameters("a provisional allow lapses: name expires_at, or the allow stands for ever".to_string()));
    }
    let pool = state.store.pool(&state.client, &arguments.domain).await?;
    let appended = store::entries::determine(
        pool,
        &Append {
            domain: arguments.domain.clone(),
            subject: parameters.subject,
            kind: parameters.kind,
            verdict: parameters.verdict.as_str().to_string(),
            basis: "review".to_string(),
            provisional: parameters.provisional,
            desired,
            review_by,
            expires_at,
            approved_by: Some(who.to_string()),
        },
    )
    .await?;
    Ok(json!({
        "subject": appended.subject,
        "kind": appended.kind,
        "seq": appended.seq,
        "verdict": appended.verdict,
        "hash": appended.hash,
        "unchanged": appended.unchanged,
    }))
}
