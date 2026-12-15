//! What a link is to.

use crate::daemon::reference::Remote;
use crate::shared::Identity;

use super::Tab;

/// An agent, once and for all: its template and its index.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Agent {
    /// The template the agent was made from, by id.
    pub template: String,
    /// Its number among the agents ever made from that template.
    pub index: u64,
}

/// The thing a link is to, named once and for all: rule 3 of
/// [`link`](super).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    /// An account, by its identity.
    Account(Identity),
    /// An agent.
    Agent(Agent),
    /// A tool of the daemon the link is read against, by its template
    /// and whose it is.
    Tool {
        /// The tool template, by id.
        template: String,
        /// The one agent it is for, where its image's scope is
        /// `instance`; `None` where it is `template`.
        agent: Option<Agent>,
    },
    /// Another daemon's tool, which an agent of the daemon the link is
    /// read against lists.
    RemoteTool {
        /// The tool template, by id.
        template: String,
        /// Where the tool is: the daemon, by the ID of the record the
        /// daemon the link is read against keeps of it, the way beyond
        /// it, and the agent it is for there, as the listing names it.
        remote: Remote,
    },
}

impl Target {
    /// The family's word, as a link writes it.
    pub fn family(&self) -> &'static str {
        match self {
            Target::Account(_) => "accounts",
            Target::Agent(_) => "agents",
            Target::Tool { .. } => "tools",
            Target::RemoteTool { .. } => "remote-tools",
        }
    }

    /// Whether a thing of this kind has the tab: rule 4. Whether this
    /// one does — a tool whose image declares no frontend has none —
    /// is found when the link is pressed.
    pub fn has(&self, tab: Tab) -> bool {
        match self {
            Target::Account(_) | Target::RemoteTool { .. } => tab == Tab::Logs,
            Target::Agent(_) => tab != Tab::Frontend,
            Target::Tool { .. } => true,
        }
    }
}
