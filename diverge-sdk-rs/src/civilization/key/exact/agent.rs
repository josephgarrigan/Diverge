//! One agent, once and for all.

use serde::{Deserialize, Serialize};

/// One agent, by the template it was made from and its number among
/// every agent the civilization ever made from that template. The pair is
/// given to nothing else ever, so one that is deleted is named by
/// nothing after. No other member decodes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ExactAgent")]
#[serde(deny_unknown_fields)]
pub struct Agent {
    /// The template the agent was made from, by id.
    pub template: String,
    /// The agent's number among all agents the civilization ever made
    /// from that template.
    pub index: u64,
}

/// The same agent, its name left out.
impl From<super::super::Agent> for Agent {
    fn from(agent: super::super::Agent) -> Self {
        Agent { template: agent.template, index: agent.index }
    }
}
