//! `diverge run requests`: the requests over requests, as
//! [`requests`](diverge_sdk::civilization::endpoints::requests) states them.

use clap::Subcommand;

use crate::run::{Emitter, Error, Target};

pub mod create;
pub mod list;
pub mod respond;

/// The requests over requests.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Requests {
    /// Make a request of accounts and tools, and wait for the one
    /// answer it gets.
    Create(create::Arguments),
    /// List the requests made of this account, and, with `--watch`,
    /// keep the list.
    List(list::Arguments),
    /// Answer a request made of this account, by its id.
    Respond(respond::Arguments),
}

/// The request put, by its leaf.
pub async fn run(command: Requests, target: &Target<'_>, emitter: &mut Emitter) -> Result<(), Error> {
    match command {
        Requests::Create(arguments) => create::run(arguments, target, emitter).await,
        Requests::List(arguments) => list::run(arguments, target, emitter).await,
        Requests::Respond(arguments) => respond::run(arguments, target, emitter).await,
    }
}
