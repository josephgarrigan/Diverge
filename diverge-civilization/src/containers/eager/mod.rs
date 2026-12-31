//! Eager tools: the tools an attachment keeps; and eager agents, the
//! agents kept for as long as they are.
//!
//! An eager tool is a tool whose image's `mode` is `eager`. It is
//! deployed, held and undeployed as every tool is, by the one set of holds
//! [`idle_tool`](crate::containers::idle_tool) states, and `eager` is
//! exactly one hold more: any agent that has it, by its template or
//! attached, whether or not that agent runs, or anything that names it
//! its authorizer. While there is one the tool is KEPT: its container
//! started at the create, the attach or the naming that first held it,
//! started again whenever its run ends, and started at every boot of the
//! civilization's. Once there is none it is kept no more, and its run is
//! its idle clock's like any other: undeployed `idle_seconds` after the
//! last hold left it, deployed again by the next thing that uses it, and
//! kept again by the next thing that holds it so. A tool's row goes with
//! its own delete or with an agent's; either stops its run.
//!
//! [`held`] is the one way in: what holds a tool so read anew, and the
//! tool kept or kept no more by it — its [`State`] made and its
//! [`supervise`] task started, which says each start's [`Outcome`] on
//! the state, or both let go; [`up`] waits for a kept tool's start;
//! [`retire`] is what a delete does to a tool's keeping and its run;
//! [`boot`] is every eager tool so held brought up at the civilization's
//! start; and [`stop_all`] is the civilization stopping, the supervisors
//! stilled before the runs are stopped so that none comes back.
//!
//! An eager agent is an agent whose template's image's `mode` is
//! `eager`: KEPT from its creation, or the civilization's start, to its
//! delete — its container started, started again whenever its run
//! ends, and never stopped by its idle clock. [`keep_agent`] keeps one,
//! [`supervise_agent`] runs it, and [`unkeep_agent`] lets it go; the
//! boot and the civilization's stop take the agents as they take the tools.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod agent;
mod boot;
mod held;
mod keep;
mod outcome;
mod retire;
mod state;
mod stop_all;
mod supervise;
mod up;

pub use agent::*;
pub use boot::*;
pub use held::*;
use keep::*;
pub use outcome::*;
pub use retire::*;
pub use state::*;
pub use stop_all::*;
pub use supervise::*;
pub use up::*;
