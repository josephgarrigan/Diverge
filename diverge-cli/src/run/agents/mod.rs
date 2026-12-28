//! `diverge run agents …`.
//!
//! The requests over agents, and their templates. One file per request,
//! one folder per family within: the tree of files is the tree of
//! subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod attach;
pub mod connect;
pub mod create;
pub mod delete;
pub mod detach;
#[cfg(feature = "host")]
pub mod download;
pub mod exec;
pub mod filetree;
pub mod get;
pub mod memory_usage;
pub mod disk_usage;
pub mod list;
pub mod message;
pub mod rename;
pub mod tag;
pub mod templates;
#[cfg(feature = "host")]
pub mod terminal;
pub mod transfer;
pub mod untag;
#[cfg(feature = "host")]
pub mod upload;

/// The requests over agents, and their templates.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Agents {
    /// Creating an agent under a name.
    Create(create::Arguments),
    /// Deleting an agent by name.
    Delete(delete::Arguments),
    /// Downloading a file or a directory out of an agent.
    #[cfg(feature = "host")]
    Download(download::Arguments),
    /// Renaming an agent, or leaving it with no name.
    Rename(rename::Arguments),
    /// Attaching a tool to an agent.
    Attach(attach::Arguments),
    /// Detaching tools from an agent, all of them or none.
    Detach(detach::Arguments),
    /// Watching an agent's container's filesystem, whole.
    Filetree(filetree::Arguments),
    /// Running one command in an agent's container, its output streamed.
    Exec(exec::Arguments),
    /// An interactive shell in an agent's container, on a terminal.
    #[cfg(feature = "host")]
    Terminal(terminal::Arguments),
    /// MCP as an agent: its tools and resources, held for one MCP
    /// exchange.
    #[command(subcommand)]
    Connect(connect::Connect),
    /// Getting one agent.
    Get(get::Arguments),
    /// How much memory an agent's container is using now.
    MemoryUsage(memory_usage::Arguments),
    /// How much of its own disk an agent's container is using now.
    DiskUsage(disk_usage::Arguments),
    /// Listing a caller's agents.
    List(list::Arguments),
    /// Asking an agent something: a chat message, or a structured
    /// decision.
    Message(message::Arguments),
    /// Putting tags on an agent.
    Tag(tag::Arguments),
    /// The requests over agent templates.
    #[command(subcommand)]
    Templates(templates::Templates),
    /// Copying a file or a directory out of an agent's container into
    /// an agent or a tool, without the
    /// client in between.
    Transfer(transfer::Arguments),
    /// Taking tags off an agent.
    Untag(untag::Arguments),
    /// Uploading files into an agent's container.
    #[cfg(feature = "host")]
    Upload(upload::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(command: Agents, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Agents::Create(arguments) => create::run(arguments, target, emitter).await,
        Agents::Delete(arguments) => delete::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Agents::Download(arguments) => download::run(arguments, target, emitter).await,
        Agents::Rename(arguments) => rename::run(arguments, target, emitter).await,
        Agents::Attach(arguments) => attach::run(arguments, target, emitter).await,
        Agents::Detach(arguments) => detach::run(arguments, target, emitter).await,
        Agents::Exec(arguments) => exec::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Agents::Terminal(arguments) => terminal::run(arguments, target, emitter).await,
        Agents::Connect(command) => connect::run(command, target, emitter).await,
        Agents::Filetree(arguments) => filetree::run(arguments, target, emitter).await,
        Agents::Get(arguments) => get::run(arguments, target, emitter).await,
        Agents::MemoryUsage(arguments) => memory_usage::run(arguments, target, emitter).await,
        Agents::DiskUsage(arguments) => disk_usage::run(arguments, target, emitter).await,
        Agents::List(arguments) => list::run(arguments, target, emitter).await,
        Agents::Message(arguments) => message::run(arguments, target, emitter).await,
        Agents::Tag(arguments) => tag::run(arguments, target, emitter).await,
        Agents::Templates(command) => templates::run(command, target, emitter).await,
        Agents::Transfer(arguments) => transfer::run(arguments, target, emitter).await,
        Agents::Untag(arguments) => untag::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Agents::Upload(arguments) => upload::run(arguments, target, emitter).await,
    }
}
