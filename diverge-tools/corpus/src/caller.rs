//! Who is calling, as the daemon attested it.
//!
//! The daemon sets one key on the `_meta` of every request a tool
//! receives — [`diverge.network`](diverge_sdk::shared::mcp::KEY) — and
//! replaces whatever arrived under it. Nothing here reads a caller the
//! request names in its arguments: a corpus that recorded a name the
//! caller chose would be a ledger of claims, not of who acted.
//!
//! # Where that replacement happens, and what it does not cover
//!
//! The replacement is the proxy's, on the daemon's path: the proxy sets
//! `_meta` and then dials this program's loopback port. A request that
//! reaches that port by any other route never passed the proxy, and the
//! program cannot tell the difference — so the boundary that keeps a
//! forged name out is the **container**, not the socket. Nothing
//! untrusted runs inside a tool's container; a container is one
//! program, and anyone who can start a second process in it already
//! owns the first.

use diverge_sdk::shared::mcp::attestation::{Caller, Tool as Attested};
use rmcp::model::MetaObject;

use crate::failure::Failure;

/// The caller the daemon attested on a request's `_meta`, if it
/// attested one this tool can read.
pub fn read(meta: &MetaObject) -> Option<Caller> {
    let value = meta.get(diverge_sdk::shared::mcp::KEY)?;
    serde_json::from_value(value.clone()).ok()
}

/// The caller, as the label a receipt carries and a pattern is matched
/// against: stable, and never the caller's own word for itself.
///
/// - an agent: `agent:<template>#<index>`, the key that names it once
///   and for all, whatever its name;
/// - a created or connected tool: `tool:<template>#<index>`;
/// - a dependency tool: `tool:dependency:<template>`, which is one per
///   agent and not one of a series;
/// - a client: `client:<subject>`, the identity the daemon established
///   at the handshake.
///
/// The public is refused: a corpus's receipts are for participants the
/// daemon knows. A tool's kind is matched by its typed variants, so a
/// member the SDK changes fails to compile here rather than arriving in
/// a receipt as `tool:unknown`.
pub fn who(meta: &MetaObject) -> Result<String, Failure> {
    match read(meta) {
        Some(Caller::Agent(agent)) => Ok(format!("agent:{}#{}", agent.key.template, agent.key.index)),
        Some(Caller::Tool { tool, .. }) => Ok(match tool {
            Attested::Created { template, index, .. } | Attested::Connected { template, index, .. } => format!("tool:{template}#{index}"),
            Attested::Dependency { template, .. } => format!("tool:dependency:{template}"),
        }),
        Some(Caller::Client { identity, .. }) => Ok(format!("client:{}", identity.subject)),
        Some(Caller::Public { .. }) | None => Err(Failure::NoCaller),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(caller: serde_json::Value) -> MetaObject {
        serde_json::from_value(serde_json::json!({ diverge_sdk::shared::mcp::KEY: caller })).expect("a meta object")
    }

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
        let label = who(&meta(serde_json::json!({
            "kind": "client",
            "identity": { "issuer": "https://identity.diverge.network", "subject": "captain" },
            "scope": "3f9b0f0e-0000-4000-8000-000000000000"
        })))
        .expect("a caller");
        assert_eq!(label, "client:captain");
    }

    /// An agent is its template and index, whatever it calls itself.
    #[test]
    fn an_agent_is_its_key() {
        let label = who(&meta(serde_json::json!({
            "kind": "agent",
            "image": { "digest": "sha256:".to_string() + &"0".repeat(64) },
            "template": "template-a",
            "index": 3,
            "name": "lookout"
        })))
        .expect("a caller");
        assert_eq!(label, "agent:template-a#3");
    }

    /// A dependency tool is labelled by its template: it is one per
    /// agent, not one of a series, and there is no index to name.
    #[test]
    fn a_dependency_tool_is_its_template() {
        let label = who(&meta(serde_json::json!({
            "kind": "tool",
            "tool": {
                "kind": "dependency",
                "image": { "digest": "sha256:".to_string() + &"0".repeat(64) },
                "template": "notes",
                "owner": "template"
            },
            "scope": "3f9b0f0e-0000-4000-8000-000000000000"
        })))
        .expect("a caller");
        assert_eq!(label, "tool:dependency:notes");
    }
}
