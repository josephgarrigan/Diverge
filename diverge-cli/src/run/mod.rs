//! The `run` command: one request to a daemon, its answers printed.
//!
//! `diverge run <family> [<family>…] <request> [BODY]`: the tree of
//! subcommands is the daemon's own tree of families and requests —
//! `agents create`, `tools templates list`,
//! `tools connect list-tools`, `daemons add`, `events list`
//! — and the tree of files
//! under this module is the same tree, one folder per family and one
//! file per request, each file holding the request's arguments and its
//! run. What a request alone takes is on its own leaf: the eight that
//! read or write files take `--path`, the connect holds its scope for
//! the one MCP exchange its own subcommand names; and one request,
//! `volumes fuse-serve`, is stated and never put, since it answers a
//! filesystem for as long as its scope is held; nothing is checked at
//! run time that the command line did not already shape.
//! Beneath every request are `request-schema`, which prints the JSON
//! Schema of the body it takes as the SDK states it, and
//! `response-schema`, which prints the one JSON Schema of every line
//! the request can print — the endpoint's own frames, and the lines the
//! command prints itself — before any jq; neither dials: see
//! [`request_schema()`] and [`response_schema()`], and [`Below`].
//! Every body may carry `relay`, naming a daemon record and an
//! account on it: the daemon dialled then serves the request on that
//! daemon as that account, a conduit, and the answers come back as
//! the request's own.
//!
//! The selected daemon is the [`Target`], dialled with the SDK's
//! [`dial`](diverge_sdk::wire::client::dial::dial) as the selected
//! account — see [`Account`] — by the leaf that puts a request; the leaf decodes its
//! [`body`] as the SDK's own request type and puts it
//! through the [`shape`] its exchange has, printing every answer
//! frame through the [`Emitter`] as one compact JSON line, each
//! through the jq filter when there is one, and each the moment it
//! is had — nothing is collected and printed later. Nothing stays open past
//! its answer: a list ends at its `listed` frame and a container's
//! filetree at its first snapshot — unless `--watch`, which keeps
//! either open for every change after, for a program that ends the
//! command when it is done — a logs request ends where it asked to,
//! and a connect once the one MCP exchange its subcommand names is
//! answered. A timeout abandons the request and ends the run with
//! [`Error::Timeout`].
//!
//! # As a library
//!
//! Everything here but the binary's own command is built without the
//! crate's `host` feature, with nothing of the host's: no root, no
//! document, no identities. A program then puts requests with a
//! [`Line`], which is a command line parsed, a [`Dial`] of its own
//! for how the daemon is reached, and has back what the binary would
//! have printed, [`Captured`]. The requests that are the host's own —
//! a terminal, a file of this machine downloaded to or uploaded from,
//! an identity signed in on it — are not in that build.
//!
//! A run is not a future that may move between threads: the jq it
//! prints through is not. A program whose runtime moves its tasks
//! runs one on a thread of its own, as with `spawn_blocking` and the
//! runtime's `block_on`.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

#[cfg(feature = "host")]
use std::path::Path;
use std::time::Duration;

#[cfg(feature = "host")]
use clap::Args;
use clap::{CommandFactory as _, FromArgMatches as _, Parser, Subcommand};

#[cfg(feature = "host")]
use crate::config::Selected;

mod below;
mod body;
mod emit;
mod error;
mod request_schema;
mod response_schema;
mod target;

pub mod shape;

pub mod accounts;
pub mod agents;
pub mod daemons;
pub mod events;
pub mod identities;
pub mod images;
pub mod info;
pub mod logs;
pub mod postgres;
pub mod providers;
pub mod requests;
pub mod roles;
pub mod tools;
pub mod volumes;

pub use below::*;
pub use body::*;
pub use emit::*;
pub use error::*;
pub use request_schema::*;
pub use response_schema::*;
pub use target::*;

/// The command: which daemon, as whom, how the answers are printed,
/// how long it may take, and the request.
#[cfg(feature = "host")]
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct Run {
    /// The daemon to dial, by its name in the document. Absent, the
    /// document's default.
    #[arg(long, global = true, value_name = "NAME")]
    pub daemon: Option<String>,
    /// The account to dial as, by its name under the daemon. Absent,
    /// the daemon's default.
    #[arg(long, global = true, value_name = "NAME")]
    pub account: Option<String>,
    /// A jq filter run over every answer frame: each value it yields is
    /// a line, and a frame it yields nothing for, or only `null`, is
    /// not printed.
    #[arg(long, global = true, value_name = "FILTER")]
    pub jq: Option<String>,
    /// How many seconds the request may take, dialling included; a
    /// request not complete by then is abandoned and the run ends with
    /// an error. Absent, no limit.
    #[arg(long, global = true, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// The request, by its family and its name.
    #[command(subcommand)]
    pub command: Command,
}

/// One command line of `run`, for a program that puts requests as a
/// library: what follows `diverge run`, with no daemon and no account
/// to name. The daemon is whichever its [`Dial`] reaches, and the one
/// who asks is whoever that connection is. Its output is kept, and
/// answered: see [`Line::run`].
///
/// The `diverge` binary does not use it: its own command is [`Run`].
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
pub struct Line {
    /// A jq filter run over every answer frame: each value it yields is
    /// a line, and a frame it yields nothing for, or only `null`, is
    /// not printed.
    #[arg(long, global = true, value_name = "FILTER")]
    pub jq: Option<String>,
    /// How many seconds the request may take, dialling included; a
    /// request not complete by then is abandoned and the run ends with
    /// an error. Absent, no limit.
    #[arg(long, global = true, value_name = "SECONDS")]
    pub timeout: Option<u64>,
    /// The request, by its family and its name.
    #[command(subcommand)]
    pub command: Command,
}

impl Line {
    /// `arguments` parsed as a line, the program named `name` in what
    /// clap prints. `Err` is what clap printed in the line's place,
    /// on the stream and with the code it would have: a help text on
    /// the standard output with `0`, or a refusal on the standard
    /// error with `2`.
    pub fn parse(name: &'static str, arguments: Vec<String>) -> Result<Line, Captured> {
        let command = Line::command().name(name).bin_name(name);
        let said = |error: clap::Error| {
            let text = error.render().to_string().into_bytes();
            match error.use_stderr() {
                true => Captured { stdout: Vec::new(), stderr: text, code: error.exit_code() },
                false => Captured { stdout: text, stderr: Vec::new(), code: error.exit_code() },
            }
        };
        let matches = command.try_get_matches_from(std::iter::once(name.to_string()).chain(arguments)).map_err(said)?;
        Line::from_arg_matches(&matches).map_err(said)
    }

    /// The request put to the daemon `dial` reaches — within
    /// [`timeout`](Self::timeout), when there is one — and what it
    /// printed, kept: every answer as the `diverge` binary prints it,
    /// a failure as the line the binary reports it with, and the code
    /// the binary would have exited with.
    ///
    /// A run that is abandoned at its timeout answers what was printed
    /// by then, and the timeout as its failure. The request is dropped
    /// with its connection, which is how the daemon is told.
    ///
    /// Its standard input is empty: a request that reads its body or
    /// its answers from it reads none.
    pub async fn run(self, dial: &dyn Dial) -> Captured {
        let mut emitter = match Emitter::kept(self.jq, Vec::new()) {
            Ok(emitter) => emitter,
            Err(error) => return Captured { stdout: Vec::new(), stderr: failure(&error).into_bytes(), code: 1 },
        };
        let target = Target::new(dial);
        let outcome = {
            // On the heap: the largest of the requests is a future too
            // large for a thread's stack where nothing is optimised.
            let exchange = Box::pin(dispatch(self.command, &target, &mut emitter));
            match self.timeout {
                None => exchange.await,
                Some(seconds) => match tokio::time::timeout(Duration::from_secs(seconds), exchange).await {
                    Ok(outcome) => outcome,
                    Err(_) => Err(Error::Timeout(seconds)),
                },
            }
        };
        emitter.finish(outcome)
    }
}

/// The families: one folder each.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Command {
    /// The requests over accounts.
    #[command(subcommand)]
    Accounts(accounts::Accounts),
    /// The requests over agents, and their templates.
    #[command(subcommand)]
    Agents(agents::Agents),
    /// The requests over the remote daemons' records: relays and
    /// the tools an agent lists from another daemon name them.
    #[command(subcommand)]
    Daemons(daemons::Daemons),
    /// The requests over events: the graph of who sent what to whom
    /// through the daemon.
    #[command(subcommand)]
    Events(events::Events),
    /// The requests over images: building one, pushing one, listing
    /// the daemon's Stores, getting one of them, and reading one.
    #[command(subcommand)]
    Images(images::Images),
    /// The requests over the daemon's host's identities: its issuers,
    /// and the subjects at one.
    #[command(subcommand)]
    Identities(identities::Identities),
    /// Asking what the daemon is: its version.
    Info(info::Arguments),
    /// Reading a log: an agent's or a tool's, the subject named.
    Logs(logs::Arguments),
    /// The requests over the database.
    #[command(subcommand)]
    Postgres(postgres::Postgres),
    /// The requests over providers: their records — added, edited,
    /// deleted, enabled, disabled, tagged — and the identities
    /// announced on them.
    #[command(subcommand)]
    Providers(providers::Providers),
    /// The requests over requests: making one of accounts and tools,
    /// and hearing and answering the ones made of this account.
    #[command(subcommand)]
    Requests(requests::Requests),
    /// The requests over roles.
    #[command(subcommand)]
    Roles(roles::Roles),
    /// The requests over tools, and their templates.
    #[command(subcommand)]
    Tools(tools::Tools),
    /// The requests over volumes.
    #[command(subcommand)]
    Volumes(volumes::Volumes),
}

/// Put the request `run` names to the daemon `selected` names, as
/// its account: the leaf run — within `--timeout`, when one is given
/// — dialling the daemon if its command line puts a request, and
/// every answer printed.
#[cfg(feature = "host")]
pub async fn run(root: &Path, selected: &Selected<'_>, run: Run) -> Result<(), Error> {
    let mut emitter = Emitter::new(run.jq)?;
    let account = Account {
        address: &selected.daemon.address,
        root,
        account: selected.account,
        expected: selected.daemon.identity.as_ref(),
    };
    let target = Target::of(&account);
    let exchange = async { dispatch(run.command, &target, &mut emitter).await };
    match run.timeout {
        None => exchange.await,
        Some(seconds) => match tokio::time::timeout(Duration::from_secs(seconds), exchange).await {
            Ok(outcome) => outcome,
            Err(_) => Err(Error::Timeout(seconds)),
        },
    }
}

/// The request put, by its family: to the daemon `target` reaches, its
/// answers printed through `emitter`. What both a [`Run`] and a
/// [`Line`] come to.
pub async fn dispatch(
    command: Command,
    target: &Target<'_>,
    emitter: &mut Emitter,
) -> Result<(), Error> {
    match command {
        Command::Accounts(command) => accounts::run(command, target, emitter).await,
        Command::Agents(command) => agents::run(command, target, emitter).await,
        Command::Daemons(command) => daemons::run(command, target, emitter).await,
        Command::Events(command) => events::run(command, target, emitter).await,
        Command::Images(command) => images::run(command, target, emitter).await,
        Command::Identities(command) => identities::run(command, target, emitter).await,
        Command::Info(arguments) => info::run(arguments, target, emitter).await,
        Command::Logs(arguments) => logs::run(arguments, target, emitter).await,
        Command::Postgres(command) => postgres::run(command, target, emitter).await,
        Command::Providers(command) => providers::run(command, target, emitter).await,
        Command::Requests(command) => requests::run(command, target, emitter).await,
        Command::Roles(command) => roles::run(command, target, emitter).await,
        Command::Tools(command) => tools::run(command, target, emitter).await,
        Command::Volumes(command) => volumes::run(command, target, emitter).await,
    }
}
