//! The work layer: containers running on providers, and everything
//! that runs through them.
//!
//! An agent or a tool is its record; the container is work made from
//! it when it is first used and ended when it has gone unused for
//! `idle_seconds`, or stopped with the civilization. [`agent`] and
//! [`deploy::tool`] make the run — the providers it may run on, [`candidates`], tried
//! in order; the [`answerers`] that take the
//! provider's asks on the run scope; the `run` opened — and
//! [`stop_agent`], [`ended_agent`], [`ended_tool`] and [`stop_all`]
//! end it; [`pump`] reads the agent's conversation off the run into
//! its log and keeps whether a loop runs; [`idle`] is the clock,
//! running only while the agent is not active — no loop, and nothing
//! [`Inflight`] — and [`idle_tool`] every tool's, running only
//! while nothing holds the tool, which states every hold there is;
//! [`message`] is the one way into an agent;
//! [`use_tool`] is "one container per tool", deployed for the first
//! thing that uses it and undeployed by its clock `idle_seconds`
//! after the last hold left it, whatever the tool is — of either mode
//! and scope; [`Holds`] are what
//! holds a tool from outside its run, and [`Holding`] an agent's hold
//! on every tool it is served, while it is in setup past its
//! registration, has a message on its way or is active;
//! [`hold`], [`listed`] and [`unlisted`] keep a running agent's served
//! set in step with what an attach and a detach make its record list; [`reap`] and
//! [`gone`] remove a tool nothing has any more, and [`sweep`] does at
//! the civilization's start;
//! [`mcp`] is the one tool list an agent sees and the routing of its
//! calls; [`deploy`] records a container's declared dependencies as
//! tools under their owners and deploys them then and there
//! — a lazy tool of the agent's own, and an eager tool, which
//! [`eager`] keeps for as long as any agent has it — and deploys
//! every tool an agent is served, whichever kind, at the agent's
//! start and before a message is delivered to it, the first that
//! cannot be deployed failing the start or the message;
//! [`images`] answers a
//! provider's image asks from the other providers connected. [`Key`]
//! names a container by its row, [`ToolKey`] a tool; [`AgentRun`] and [`ToolRun`] are what is
//! live for one; [`container`] and [`tool_container`] are the request
//! an agent's run and a tool's run is, and
//! [`pump_tool`] reads a tool container's activity to its end;
//! [`Stamp`] is what a run is attested and recorded as, its agent's
//! name read as it is now;
//! [`events`] writes the graph of who sent what to whom, at the
//! seams the exchanges pass through;
//! [`Opened`] is a run as a file operation works on it, and
//! [`files`] what is in it: the container's tree whole, and what is
//! at one path of it.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod activity;
mod arrivals;
mod attached;
mod build;
mod error;
pub mod capable;
mod holding;
mod holds;
mod idle;
mod inflight;
mod key;
mod opened;
mod provider;
mod pump;
mod pump_tool;
mod reap;
mod revive;
mod run;
mod stamp;
mod start;
mod stop;
mod tools;

pub mod files;

pub mod answerers;
pub mod deploy;
pub mod events;
pub mod images;
pub mod lifecycle;
pub mod mcp;
pub mod message;
pub mod permissions;
pub mod eager;
pub mod tool_log;

pub use activity::*;
pub use arrivals::*;
pub use attached::*;
pub use build::*;
pub use error::*;
pub use holding::*;
pub use holds::*;
pub use idle::*;
pub use inflight::*;
pub use key::*;
pub use opened::*;
pub use provider::*;
pub use pump::*;
pub use pump_tool::*;
pub use reap::*;
pub use run::*;
pub use stamp::*;
pub use start::*;
pub use stop::*;
pub use tools::*;
