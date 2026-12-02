//! Who is calling, as the daemon attested it.
//!
//! The daemon sets one key on the `_meta` of every request a tool
//! receives — [`diverge.network`](diverge_sdk::shared::mcp::KEY) — and
//! replaces whatever arrived under it. Nothing here reads a caller the
//! request names in its arguments: a corpus that recorded a name the
//! caller chose would be a ledger of claims, not of who acted.

use diverge_sdk::shared::mcp::attestation::Caller;
use rmcp::model::MetaObject;

use crate::failure::Failure;

/// The caller the daemon attested on a request's `_meta`, if it
/// attested one this tool can read.
pub fn read(meta: &MetaObject) -> Option<Caller> {
    let value = meta.get(diverge_sdk::shared::mcp::KEY)?;
    serde_json::from_value(value.clone()).ok()
}

/// The caller, as the label a receipt carries: stable, and never the
/// caller's own word for itself.
///
/// - an agent: `agent:<template>#<index>`, the key that names it once
///   and for all, whatever its name;
/// - a tool: `tool:<template>#<index>`, or `tool:<template>` for a
///   dependency tool, which is one per agent and not one of a series;
/// - a client: `client:<subject>`, the identity the daemon established
///   at the handshake.
///
/// The public is refused: a corpus's receipts are for participants the
/// daemon knows.
pub fn who(meta: &MetaObject) -> Result<String, Failure> {
    match read(meta) {
        Some(Caller::Agent(agent)) => Ok(format!("agent:{}#{}", agent.key.template, agent.key.index)),
        Some(Caller::Tool { tool, .. }) => {
            let value = serde_json::to_value(&tool).expect("a tool is JSON");
            let template = value.get("template").and_then(|member| member.as_str()).unwrap_or("unknown");
            match value.get("index").and_then(|member| member.as_u64()) {
                Some(index) => Ok(format!("tool:{template}#{index}")),
                None => Ok(format!("tool:{template}")),
            }
        }
        Some(Caller::Client { identity, .. }) => Ok(format!("client:{}", identity.subject)),
        Some(Caller::Public { .. }) | None => Err(Failure::NoCaller),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing under the daemon's key is no caller, so no receipt can
    /// be written with a name the request chose.
    #[test]
    fn nothing_under_the_key_is_no_caller() {
        assert!(who(&MetaObject::default()).is_err());
    }

    /// A client is labelled by the identity the daemon established, and
    /// nothing the request sent beside it.
    #[test]
    fn a_client_is_its_subject() {
        let meta: MetaObject = serde_json::from_value(serde_json::json!({
            diverge_sdk::shared::mcp::KEY: {
                "kind": "client",
                "identity": { "issuer": "https://identity.diverge.network", "subject": "captain" },
                "scope": "3f9b0f0e-0000-4000-8000-000000000000"
            }
        }))
        .expect("a meta object");
        assert_eq!(who(&meta).expect("a caller"), "client:captain");
    }
}
