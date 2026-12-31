//! Which agents have a tool, whose it is and whether it
//! runs, loaded.

use diverge_sdk::civilization::agent_log::Provider;
use diverge_sdk::civilization::endpoints::tools::list::server::response::{Listed, Run};
use diverge_sdk::civilization::key;
use sqlx::PgConnection;

use crate::containers::ToolRun;
use crate::civilization::Civilization;
use crate::judge::filter::tools::Facts;
use crate::store::tools::Tool;
use crate::store::{self, ToolId, agents, tools};

/// What a row does not carry: whose the tool is, as the wire names
/// it, the agents that have it, and its run.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// Whose it is.
    pub owner: key::Owner,
    /// The agents that have it, in the order they came to.
    pub agents: Vec<key::Agent>,
    /// Its run, while its container is up.
    pub run: Option<Run>,
    /// Whether it is working now: a call or a read in flight.
    pub active: bool,
}

impl Loaded {
    /// The facts a filter judges the tool by.
    pub fn facts<'a>(&'a self, tool: &'a Tool) -> Facts<'a> {
        Facts {
            tool,
            owner: &self.owner,
            agents: &self.agents,
            deployed: self.run.is_some(),
        }
    }

    /// The tool as a list reports it, its template's arguments with it
    /// where `arguments` says so.
    pub fn report(self, tool: &Tool, arguments: bool) -> Listed {
        tool.report(self.owner, self.agents, self.active, self.run, arguments)
    }
}

/// The run as the list reports it: where it runs, and under what id.
pub fn run_of(run: &ToolRun) -> Run {
    Run {
        provider: Provider {
            identity: run.provider.clone(),
        },
        id: run.container.clone(),
    }
}

/// The tool's owner, the agents that have it and its run, loaded now. `None` for a
/// per-agent tool whose agent is gone, which is a row on its way out.
pub async fn load(conn: &mut PgConnection, civilization: &Civilization, tool: &Tool) -> Result<Option<Loaded>, store::Error> {
    let owner_agent = match tool.owner_agent {
        Some(id) => agents::by_id(conn, id, false).await?,
        None => None,
    };
    let Some(owner) = tool.owner(owner_agent.as_ref()) else {
        return Ok(None);
    };
    let agents = had_by(conn, tool.id).await?;
    let run = civilization.live.tool_run(tool.id).await.map(|run| run_of(&run));
    let active = civilization.live.is_busy(tool.id).await;
    Ok(Some(Loaded { owner, agents, run, active }))
}

/// The agents that have the tool, in the order they came to.
pub async fn had_by(conn: &mut PgConnection, tool: ToolId) -> Result<Vec<key::Agent>, store::Error> {
    let mut had = Vec::new();
    for hold in tools::holds::of_tool(conn, tool).await? {
        if let Some(agent) = agents::by_id(conn, hold.agent, false).await? {
            had.push(agent.key());
        }
    }
    Ok(had)
}
