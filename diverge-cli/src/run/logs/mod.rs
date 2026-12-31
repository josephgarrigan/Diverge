//! `diverge run logs …`.
//!
//! The requests over logs: what the civilization keeps of an agent, a
//! tool or an account. One file per request, one folder per family
//! within: the tree of files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod accounts;
pub mod agents;
pub mod list;
pub mod size;
pub mod tools;

/// The requests over logs.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Logs {
    /// The requests over accounts' logs.
    #[command(subcommand)]
    Accounts(accounts::Accounts),
    /// The requests over agents' logs.
    #[command(subcommand)]
    Agents(agents::Agents),
    /// Reading a log, narrowed, and perhaps watching it: an agent's, a
    /// tool's or an account's, the subject named.
    List(list::Arguments),
    /// How much disk logs take up, in bytes: those named, or every one.
    Size(size::Arguments),
    /// The requests over tools' logs.
    #[command(subcommand)]
    Tools(tools::Tools),
}

/// The request put, by its subcommand.
pub async fn run(command: Logs, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Logs::Accounts(command) => accounts::run(command, target, emitter).await,
        Logs::Agents(command) => agents::run(command, target, emitter).await,
        Logs::List(arguments) => list::run(arguments, target, emitter).await,
        Logs::Size(arguments) => size::run(arguments, target, emitter).await,
        Logs::Tools(command) => tools::run(command, target, emitter).await,
    }
}
