//! `diverge run logs agents …`.
//!
//! The requests over agents' logs. One file per request: the tree of
//! files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod delete;

/// The requests over agents' logs.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Agents {
    /// Deleting agents' logs, from the oldest entry on: all of each
    /// that is whole, or as far as an index or a time.
    Delete(delete::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(command: Agents, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Agents::Delete(arguments) => delete::run(arguments, target, emitter).await,
    }
}
