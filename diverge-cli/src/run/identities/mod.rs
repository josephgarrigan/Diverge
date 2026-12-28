//! `diverge run identities …`.
//!
//! The requests over the civilization's identities: listed, each with its
//! tags; one of them got; their tags put on and taken off; one signed in,
//! and one deleted. Not `diverge identities`, which works on this host's own. One file per request:
//! the tree of files is the tree of subcommands.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod delete;
pub mod get;
pub mod list;
#[cfg(feature = "host")]
pub mod login;
pub mod tag;
pub mod untag;

/// The requests over the civilization's identities.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Identities {
    /// Deleting one of the identities the civilization's database keeps.
    Delete(delete::Arguments),
    /// Getting one of the civilization's identities, with its tags.
    Get(get::Arguments),
    /// Listing the civilization's identities, each with its tags.
    List(list::Arguments),
    /// Putting tags on an identity.
    Tag(tag::Arguments),
    /// Taking tags off an identity.
    Untag(untag::Arguments),
    /// Signing an identity in at the civilization: the code printed,
    /// and approved in a browser here or anywhere.
    #[cfg(feature = "host")]
    Login(login::Arguments),
}

/// The request put, by its subcommand.
pub async fn run(
    command: Identities,
    target: &Target<'_>,
    emitter: &mut Emitter,
) -> Result<(), Error> {
    match command {
        Identities::Delete(arguments) => delete::run(arguments, target, emitter).await,
        Identities::Get(arguments) => get::run(arguments, target, emitter).await,
        Identities::List(arguments) => list::run(arguments, target, emitter).await,
        Identities::Tag(arguments) => tag::run(arguments, target, emitter).await,
        Identities::Untag(arguments) => untag::run(arguments, target, emitter).await,
        #[cfg(feature = "host")]
        Identities::Login(arguments) => login::run(arguments, target, emitter).await,
    }
}
