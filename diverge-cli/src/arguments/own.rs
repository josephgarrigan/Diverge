//! What `diverge cli` takes.

use clap::{Args, Subcommand};

use super::{Identity, Text};

/// The CLI's own settings: its civilizations, what
/// each of them is, and which of them is the default, each read or
/// written by itself. They are not worked on whole: there is
/// no `cli config`. A CLI setting is written whenever asked, and
/// read at every command.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum Own {
    /// List the civilizations the CLI may dial, add one, delete one, or —
    /// after a civilization's index — read or write one setting of that
    /// civilization.
    Civilizations(Civilizations),
    /// Read or write which civilization is dialled when a command names
    /// none.
    #[command(subcommand)]
    Default(Chosen),
}

/// `diverge cli civilizations …`: the list, or one civilization of it. With no
/// index, the list is worked on — `get`, `add`, `delete`. With a
/// civilization's index first, one setting of that civilization is —
/// `diverge cli civilizations 0 address get`.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct Civilizations {
    /// The index of the civilization whose setting is read or written, as
    /// `civilizations get` prints it: `0` is the first. Left out for `get`,
    /// `add` and `delete`, which work on the list.
    #[arg(value_name = "INDEX")]
    pub index: Option<usize>,
    /// What to do.
    #[command(subcommand)]
    pub command: CivilizationsCommand,
}

/// What is done to the CLI's `civilizations`, or to one of them: see
/// [`own`](crate::cli::own). The civilizations are a list, in the order
/// they were added, and the name is a member of each.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum CivilizationsCommand {
    /// The list: print the civilizations, one line each, in the order they
    /// were added: `{"index":0,"name":"local"}`. The index is what a
    /// setting of one, `delete` and `default set` take. What a civilization
    /// is, is read a setting at a time.
    Get,
    /// The list: add a civilization, after the last, with no account.
    /// Refused where the name is a civilization's already.
    Add {
        /// The name the civilization has on the command line, as
        /// `--civilization`.
        #[arg(long)]
        name: String,
        /// Where it is dialled: a WebSocket URL, or a host and port
        /// dialled as `ws://<address>/`.
        #[arg(long)]
        address: String,
    },
    /// The list: delete the civilization at an index, and its accounts with
    /// it. Refused where it is the default civilization: set another first.
    /// Every civilization after it moves one index down.
    Delete {
        /// The civilization's index, as `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
    /// One civilization: read or write where it is dialled, its `address`.
    #[command(subcommand)]
    Address(Text),
    /// One civilization: read or write which of its accounts is dialled as
    /// when a command names none, its `default`.
    #[command(subcommand)]
    Default(Chosen),
    /// One civilization: read or write the civilization's own identity, which
    /// must answer at the address where it is stated, its `identity`.
    #[command(subcommand)]
    Identity(Identity),
    /// One civilization: list the accounts the CLI may dial it as, add one,
    /// or delete one, its `accounts`.
    #[command(subcommand)]
    Accounts(CivilizationAccounts),
}

/// What is done to a default that is one of a list — the default
/// civilization among the civilizations, a civilization's default account among its
/// accounts — said by its index in that list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Subcommand)]
pub enum Chosen {
    /// Print the default, on one line: `{"index":0,"name":"local"}`,
    /// or `null` where none is named, or the one named is not in the
    /// list.
    Get,
    /// Make the one at an index the default.
    Set {
        /// Its index, as the list's `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}

/// What is done to one civilization's `accounts`: see
/// [`own`](crate::cli::own). They are a list, as the civilizations are.
#[derive(Debug, Clone, PartialEq, Eq, Subcommand)]
pub enum CivilizationAccounts {
    /// Print the accounts, one line each, in the order they were added:
    /// `{"index":0,"name":"admin","issuer":"…","subject":"…"}`. The
    /// index is what `delete` and the civilization's `default set` take.
    Get,
    /// Add an account, after the last. Refused where the name is an
    /// account's of the civilization already.
    Add {
        /// The name the account has on the command line, as
        /// `--account`.
        #[arg(long)]
        name: String,
        /// The identity's issuer, exactly as its discovery document
        /// names it.
        #[arg(long)]
        issuer: String,
        /// The identity's subject: the `sub` of its tokens.
        #[arg(long)]
        subject: String,
    },
    /// Delete the account at an index. Refused where it is the
    /// civilization's default account: set another first. Every account
    /// after it moves one index down.
    Delete {
        /// The account's index, as `get` prints it: `0` is the first.
        #[arg(value_name = "INDEX")]
        index: usize,
    },
}
