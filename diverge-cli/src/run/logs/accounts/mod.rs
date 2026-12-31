//! `diverge run logs accounts …`.
//!
//! The requests over accounts' logs. One file per request: the tree of
//! files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod delete;

/// The requests over accounts' logs.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Accounts {
    /// Deleting accounts' logs, from the oldest entry on: all of each,
    /// or as far as an index or a time.
    Delete(delete::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(command: Accounts, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Accounts::Delete(arguments) => delete::run(arguments, target, emitter).await,
    }
}
