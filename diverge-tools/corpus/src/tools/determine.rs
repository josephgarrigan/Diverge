//! `determine`: append a receipt to a determination.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::failure::Failure;
use crate::corpus::State;
use crate::store;
use crate::store::entries::Append;

/// The tool's name.
pub const NAME: &str = "determine";

/// What the tool does, as its caller reads it.
pub const DESCRIPTION: &str = "Append a determination's answer: what may happen to a subject, and under whose name. The receipt \
is never edited and never removed; a later answer is a later receipt, and every one names the caller the daemon attested.";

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

/// Append the receipt, under the caller's name.
pub async fn call(state: &State, who: &str, parameters: Parameters) -> Result<Value, Failure> {
    if parameters.subject.trim().is_empty() {
        return Err(Failure::Parameters("the subject is empty: a determination is about something".to_string()));
    }
    if parameters.kind.trim().is_empty() {
        return Err(Failure::Parameters("the kind is empty: a determination answers one question".to_string()));
    }
    let desired = match parameters.desired {
        Value::Object(_) => parameters.desired,
        Value::Null => json!({}),
        _ => return Err(Failure::Parameters("the desired state is an object".to_string())),
    };
    let pool = state.store.pool(&state.client).await?;
    let appended = store::entries::determine(
        pool,
        &Append {
            subject: parameters.subject,
            kind: parameters.kind,
            verdict: parameters.verdict.as_str().to_string(),
            basis: "review".to_string(),
            provisional: false,
            desired,
            review_by: None,
            expires_at: None,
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
    }))
}
