//! A tool of this daemon, as the store reads its row.

use chrono::{DateTime, Utc};
use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::tools::list::server::response::{Attached, Listed, Run};
use diverge_sdk::daemon::endpoints::tools::templates::{Shown, Template};
use diverge_sdk::daemon::key;
use diverge_sdk::shared::containers::info::{self, Mode, Scope};
use diverge_sdk::shared::permission::Grant;

use crate::store::agents::Agent;
use crate::store::{AgentId, ToolId};

/// A tool this daemon runs, with the template it is made from and what
/// its image's document says of it: the row, the template's body and
/// the image's document, read together. Another daemon's tool is a
/// [`RemoteTool`](super::RemoteTool), and never one of these.
#[derive(Debug, Clone, PartialEq)]
pub struct Tool {
    /// The row.
    pub id: ToolId,
    /// The tool template, by id.
    pub template: String,
    /// The template's body.
    pub declared: Template,
    /// The image's document: its mode, its scope, its limits.
    pub document: info::Tool,
    /// Whose it is, as the image's scope said when the row was made.
    pub scope: Scope,
    /// The agent it is for, where the scope is `instance`.
    pub owner_agent: Option<AgentId>,
    /// Its tags.
    pub tags: Vec<String>,
    /// What its container declared when it last started.
    pub permissions: Vec<Grant>,
    /// When its container last came up or went down.
    pub last_deployed: Option<DateTime<Utc>>,
    /// When its calls and reads in flight last began or ceased.
    pub last_active: Option<DateTime<Utc>>,
    /// When the row was made.
    pub created: DateTime<Utc>,
    /// Who made it.
    pub creator: Creator,
}

impl Tool {
    /// Whether the image's mode is eager: kept up while anything has
    /// the tool.
    pub fn is_eager(&self) -> bool {
        self.document.mode == Mode::Eager
    }

    /// The container's limits: the image's own and what the template
    /// adds, or why they cannot be said.
    pub fn limits(&self) -> Result<(u64, u64), String> {
        let memory = self.document.memory.checked_add(self.declared.extra_memory).ok_or("the image's memory and the template's extra_memory are together more than a limit can be")?;
        let disk = self.document.disk.checked_add(self.declared.extra_disk).ok_or("the image's disk and the template's extra_disk are together more than a limit can be")?;
        Ok((memory, disk))
    }

    /// Whether it is a lazy tool of one agent's own: the only kind
    /// that may mount its agent's files, and so the kind that goes
    /// down with its agent's container.
    pub fn own(&self) -> bool {
        !self.is_eager() && self.scope == Scope::Instance
    }

    /// Whose it is, on the wire: `owner_agent` being its owner's row
    /// where its scope is `instance`. `None` for an `instance` tool
    /// whose owner was not given.
    pub fn owner(&self, owner_agent: Option<&Agent>) -> Option<key::Owner> {
        Some(match self.scope {
            Scope::Instance => key::Owner::Agent(owner_agent?.key()),
            Scope::Template => key::Owner::Template,
        })
    }

    /// The tool, once and for all.
    pub fn key(&self, owner_agent: Option<&Agent>) -> Option<key::Tool> {
        Some(key::Tool {
            template: self.template.clone(),
            owner: self.owner(owner_agent)?,
        })
    }

    /// The tool as a list reports it.
    pub fn report(&self, owner: key::Owner, agents: Vec<Attached>, active: bool, run: Option<Run>, arguments: bool) -> Listed {
        Listed {
            id: self.template.clone(),
            owner,
            mode: Some(self.document.mode),
            scope: Some(self.scope),
            created: self.created,
            creator: self.creator.clone(),
            tags: self.tags.clone(),
            template: Some(Shown::of(&self.declared, arguments)),
            agents,
            active,
            last_active: self.last_active,
            deployed: run.is_some(),
            last_deployed: self.last_deployed,
            run,
            permissions: self.permissions.clone(),
            // Written in by whoever reports the tool, from the
            // daemon's exposures.
            exposures: Vec::new(),
        }
    }
}

/// A scope, as the row holds it.
pub fn scope_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Instance => "instance",
        Scope::Template => "template",
    }
}

/// A row's scope read back; `None` for `remote`, which is no image's
/// scope, and for anything else.
pub fn scope_of(name: &str) -> Option<Scope> {
    match name {
        "instance" => Some(Scope::Instance),
        "template" => Some(Scope::Template),
        _ => None,
    }
}

/// What a row is, read before it is read whole: a tool this daemon
/// runs, or another daemon's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// A tool of this daemon: a [`Tool`].
    Here,
    /// Another daemon's: a [`RemoteTool`](super::RemoteTool).
    Remote,
}
