//! `diverge run civilizations …`.
//!
//! The requests over the remote civilizations' records: each one account of
//! ours on another civilization, keyed by an ID, which relays and connected
//! tools name it by.
//! One file per request: the tree of files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod add;
pub mod delete;
pub mod edit;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;

/// The requests over the remote civilizations' records.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Civilizations {
    /// Adding a remote civilization's record.
    Add(add::Arguments),
    /// Deleting a remote civilization's record.
    Delete(delete::Arguments),
    /// Changing a remote civilization's record.
    Edit(edit::Arguments),
    /// Getting one remote civilization's record.
    Get(get::Arguments),
    /// Listing the remote civilizations' records.
    List(list::Arguments),
    /// Putting tags on a remote civilization's record.
    Tag(tag::Arguments),
    /// Taking tags off a remote civilization's record.
    Untag(untag::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(
    command: Civilizations,
    target: &Target<'_>,
    emitter: &mut Emitter,
) -> Result<(), Error> {
    match command {
        Civilizations::Add(arguments) => add::run(arguments, target, emitter).await,
        Civilizations::Delete(arguments) => delete::run(arguments, target, emitter).await,
        Civilizations::Edit(arguments) => edit::run(arguments, target, emitter).await,
        Civilizations::Get(arguments) => get::run(arguments, target, emitter).await,
        Civilizations::List(arguments) => list::run(arguments, target, emitter).await,
        Civilizations::Tag(arguments) => tag::run(arguments, target, emitter).await,
        Civilizations::Untag(arguments) => untag::run(arguments, target, emitter).await,
    }
}
