//! Which agents have a tool, whose it is and whether it
//! runs, loaded.

use diverge_sdk::daemon::agent_log::Provider;
use diverge_sdk::daemon::endpoints::tools::list::server::response::{Attached, Listed, Run};
use diverge_sdk::daemon::grant::tools::Over;
use diverge_sdk::daemon::key;
use sqlx::PgConnection;

use crate::containers::ToolRun;
use crate::daemon::Daemon;
use crate::judge::filter::tools::{Facts, What};
use crate::judge::{self, Standing};
use crate::store::tools::{RemoteTool, Tool};
use crate::store::{self, ToolId, agents, tools};

/// What a row does not carry: whose the tool is, as the wire names
/// it, the agents attached to it, and its run.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    /// Whose it is.
    pub owner: key::Owner,
    /// The agents attached, in order, each with when it last declared
    /// the template.
    pub attached: Vec<Attached>,
    /// Its run, while its container is up.
    pub run: Option<Run>,
    /// Whether it is working now: a call or a read in flight.
    pub active: bool,
}

impl Loaded {
    /// The facts a grant and a filter judge the tool by.
    pub fn facts<'a>(&'a self, tool: &'a Tool) -> Facts<'a> {
        Facts {
            what: What::Here(tool),
            owner: &self.owner,
            attached: &self.attached,
            deployed: self.run.is_some(),
        }
    }

    /// The tool as a list reports it, its template's arguments with it
    /// where `arguments` says so.
    pub fn report(self, tool: &Tool, arguments: bool) -> Listed {
        tool.report(self.owner, self.attached, self.active, self.run, arguments)
    }
}

/// The run as the list reports it: where it runs, and under what id.
pub fn run_of(run: &ToolRun) -> Run {
    Run {
        provider: Provider {
            identity: run.provider.clone(),
        },
        id: run.container.clone().unwrap_or_default(),
    }
}

/// The tool's owner, attachments and run, loaded now. `None` for a
/// per-agent tool whose agent is gone, which is a row on its way out.
pub async fn load(conn: &mut PgConnection, daemon: &Daemon, tool: &Tool) -> Result<Option<Loaded>, store::Error> {
    let owner_agent = match tool.owner_agent {
        Some(id) => agents::by_id(conn, id, false).await?,
        None => None,
    };
    let Some(owner) = tool.owner(owner_agent.as_ref()) else {
        return Ok(None);
    };
    let attached = attached_to(conn, tool.id).await?;
    let run = daemon.live.tool_run(tool.id).await.map(|run| run_of(&run));
    let active = daemon.live.is_busy(tool.id).await;
    Ok(Some(Loaded { owner, attached, run, active }))
}

/// Whether the standing may do `action` to the tool: its owner, its
/// attachments and its run loaded here. A tool whose owner agent is
/// gone is reached by nothing.
pub async fn reaches(conn: &mut PgConnection, daemon: &Daemon, standing: &Standing, action: Over, tool: &Tool) -> Result<bool, store::Error> {
    Ok(match load(conn, daemon, tool).await? {
        Some(loaded) => judge::tools::over(standing, action, &loaded.facts(tool)),
        None => false,
    })
}

/// The agents that have the tool, in the order they came to, each
/// with how: declared, listed, or both.
pub async fn attached_to(conn: &mut PgConnection, tool: ToolId) -> Result<Vec<Attached>, store::Error> {
    let mut attached = Vec::new();
    for hold in tools::holds::of_tool(conn, tool).await? {
        if let Some(agent) = agents::by_id(conn, hold.agent, false).await? {
            attached.push(Attached {
                agent: agent.key(),
                declared: hold.declared,
                listed: hold.listed,
            });
        }
    }
    Ok(attached)
}

/// What another daemon's tool's row does not carry: whose it is, as
/// the wire names it, the agents that list it, and whether this
/// daemon's connect to it is open and busy.
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteLoaded {
    /// Whose it is: the other daemon.
    pub owner: key::Owner,
    /// The agents that list it, in order.
    pub attached: Vec<Attached>,
    /// Whether this daemon's connect to it is open.
    pub deployed: bool,
    /// Whether a call or a read this daemon routed into it is
    /// unanswered.
    pub active: bool,
}

impl RemoteLoaded {
    /// The facts a grant and a filter judge the tool by.
    pub fn facts<'a>(&'a self, tool: &'a RemoteTool) -> Facts<'a> {
        Facts {
            what: What::Remote(tool),
            owner: &self.owner,
            attached: &self.attached,
            deployed: self.deployed,
        }
    }

    /// The tool as a list reports it.
    pub fn report(self, tool: &RemoteTool) -> Listed {
        tool.report(self.attached, self.active, self.deployed)
    }
}

/// Another daemon's tool's listers and connect, loaded now.
pub async fn load_remote(conn: &mut PgConnection, daemon: &Daemon, tool: &RemoteTool) -> Result<RemoteLoaded, store::Error> {
    Ok(RemoteLoaded {
        owner: key::Owner::Daemon(tool.remote.clone()),
        attached: attached_to(conn, tool.id).await?,
        deployed: daemon.live.tool_run(tool.id).await.is_some(),
        active: daemon.live.is_busy(tool.id).await,
    })
}
