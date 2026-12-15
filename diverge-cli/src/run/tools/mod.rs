//! `diverge run tools …`.
//!
//! The requests over tools. One file per request, one folder
//! per family within: the tree of files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod api;
pub mod connect;
#[cfg(feature = "host")]
pub mod download;
pub mod exec;
pub mod filetree;
pub mod frontend;
pub mod get;
pub mod memory_usage;
pub mod disk_usage;
pub mod list;
pub mod tag;
pub mod templates;
#[cfg(feature = "host")]
pub mod terminal;
pub mod transfer;
pub mod untag;
#[cfg(feature = "host")]
pub mod upload;

/// The requests over tools.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Tools {
    /// Putting one MCP exchange to a tool the daemon runs, on a
    /// connection held for that exchange.
    #[command(subcommand)]
    Connect(connect::Connect),
    /// Downloading a file or a directory out of a tool.
    #[cfg(feature = "host")]
    Download(download::Arguments),
    /// Watching a tool's container's filesystem, whole.
    Filetree(filetree::Arguments),
    /// Running one command in a tool's container, its output streamed.
    Exec(exec::Arguments),
    /// One HTTP request to a tool's frontend.
    Frontend(frontend::Arguments),
    /// One HTTP request to a tool's API.
    Api(api::Arguments),
    /// An interactive shell in a tool's container, on a terminal.
    #[cfg(feature = "host")]
    Terminal(terminal::Arguments),
    /// Getting one tool.
    Get(get::Arguments),
    /// How much memory a tool's container is using now.
    MemoryUsage(memory_usage::Arguments),
    /// How much of its own disk a tool's container is using now.
    DiskUsage(disk_usage::Arguments),
    /// Listing a caller's tools.
    List(list::Arguments),
    /// Putting tags on a tool.
    Tag(tag::Arguments),
    /// Copying a file or a directory out of a tool's
    /// container into an agent, a tool or a volume,
    /// without the client in between.
    Transfer(transfer::Arguments),
    /// The requests over tool templates.
    #[command(subcommand)]
    Templates(templates::Templates),
    /// Taking tags off a tool.
    Untag(untag::Arguments),
    /// Uploading files into a tool's container.
    #[cfg(feature = "host")]
    Upload(upload::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(
    command: Tools,
    target: &Target<'_>,
    emitter: &mut Emitter,
) -> Result<(), Error> {
    match command {
        Tools::Connect(command) => connect::run(command, target, emitter).await,
        #[cfg(feature = "host")]
        Tools::Download(arguments) => download::run(arguments, target, emitter).await,
        Tools::Exec(arguments) => exec::run(arguments, target, emitter).await,
        Tools::Frontend(arguments) => frontend::run(arguments, target, emitter).await,
        Tools::Api(arguments) => api::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Tools::Terminal(arguments) => terminal::run(arguments, target, emitter).await,
        Tools::Filetree(arguments) => filetree::run(arguments, target, emitter).await,
        Tools::Get(arguments) => get::run(arguments, target, emitter).await,
        Tools::MemoryUsage(arguments) => memory_usage::run(arguments, target, emitter).await,
        Tools::DiskUsage(arguments) => disk_usage::run(arguments, target, emitter).await,
        Tools::List(arguments) => list::run(arguments, target, emitter).await,
        Tools::Tag(arguments) => tag::run(arguments, target, emitter).await,
        Tools::Transfer(arguments) => transfer::run(arguments, target, emitter).await,
        Tools::Templates(command) => templates::run(command, target, emitter).await,
        Tools::Untag(arguments) => untag::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Tools::Upload(arguments) => upload::run(arguments, target, emitter).await,
    }
}
