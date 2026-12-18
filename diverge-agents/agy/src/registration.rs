//! One-time agent registration for the container's life.

use std::sync::OnceLock;

use crate::agent::Agent;

static AGENT: OnceLock<Agent> = OnceLock::new();

pub fn register(agent: Agent) -> Result<(), Agent> {
    AGENT.set(agent)
}

pub fn registered() -> Option<Agent> {
    AGENT.get().cloned()
}
