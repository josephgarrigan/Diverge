//! How an agent or a tool is kept running.

use serde::{Deserialize, Serialize};

/// Lazy or eager: how every agent or tool made from an image is kept
/// running, as the image itself says. Every document states one — an
/// [`Agent`](super::Agent)'s and a [`Tool`](super::Tool)'s — and none
/// leaves it out: it is what
/// the program is built to be, and no template and no declaration says
/// another. Snake case on the wire: `"lazy"`, `"eager"`.
///
/// # A lazy agent runs while something holds it
///
/// Its container is started for the first thing that uses it — a
/// message, an agents connect, a file operation, a run its own program asks
/// for — and stopped once the caller's idle time has passed with
/// nothing holding it.
///
/// # An eager agent is kept running
///
/// Its container is held for as long as the agent is: started when the
/// agent is made, started again whenever its run ends, and started at
/// every start of the caller's. The idle time never stops it. Whether
/// it is active is its runs' to say, as a lazy agent's: a run its own
/// program asks for, with nothing given it, is how it works on its own.
///
/// # A lazy tool runs while something holds it
///
/// Its container is started for the first thing that uses it and
/// stopped once the caller's idle time has passed with nothing
/// holding it. What holds a tool, of either mode and either scope: an
/// agent it is served to being started, having a message on its way
/// or being active, an exchange in flight into
/// it, a file operation, a command, a
/// terminal, a frontend request or an API request in progress on it, and any scope
/// its own program has open on the caller. Every tool an agent is
/// served, of either scope, is deployed,
/// besides, when the agent's container starts, and is then held and
/// stopped as any tool is.
///
/// A tool whose container ends unasked while an agent holds it is
/// started again at once, and a start that fails is tried again after
/// a pause, until the tool is up or no agent holds it.
///
/// # An eager tool is held by the agents that have it as well
///
/// Its container is held, besides, for as long as any agent has
/// the tool — its program declaring the tool's template, or its
/// record listing it — whether or not that agent runs: started when
/// an agent first comes to have it, started
/// again whenever its run ends, and started at every start of the
/// caller's while an agent has it. It serves no
/// agent's run in particular, so no run's end is its end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[derive(schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Run while anything holds it, stopped the caller's idle time
    /// after the last hold leaves.
    #[default]
    Lazy,
    /// An agent: kept running for as long as it is. A tool: held as a
    /// lazy tool is, and as well by any agent that has it, running
    /// or not.
    Eager,
}
