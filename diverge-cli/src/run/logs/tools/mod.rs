//! `diverge run logs tools …`.
//!
//! The requests over tools' logs. One file per request: the tree of
//! files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod delete;

/// The requests over tools' logs.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Tools {
    /// Deleting tools' logs, from the oldest entry on: all of each
    /// that is finished, or as far as an index or a time.
    Delete(delete::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(command: Tools, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Tools::Delete(arguments) => delete::run(arguments, target, emitter).await,
    }
}
