//! The Diverge CLI: the daemon's client as a program.
//!
//! `diverge` dials one daemon as one account and puts the daemon's
//! requests on the command line. Which daemon and which account are
//! the document's, `cli.yaml` under the ROOT: the root is
//! `--config <dir>`, else `DIVERGE_CONFIG`, else `.diverge` under the
//! home directory, as every Diverge program finds its root; see
//! [`config`]. The document names daemons by address, each
//! with named accounts — each an `(issuer, subject)`, one of the
//! root's OpenID Connect identities — and a default account, and a
//! default daemon; with no file it is the built-in default, the daemon
//! `local` on this host at the daemon's own default port, with no
//! account. No token is in the document: every identity is under the
//! root's `identities/`, which the command `identities` signs in — by
//! a device code, the command ended once the code is printed and its
//! wait left behind, see [`detach`]; or, at Diverge's own issuer,
//! approved by the command itself and waited for, see [`ours`] —
//! lists and removes, and no command prints a token.
//!
//! [`arguments`] is the command line; [`cli`] runs it. Every request of
//! the daemon's wire is reached under the one command `run`, as a
//! subcommand under its family — `run agents create`, `run
//! tools templates list` — with the daemon and the account
//! by name, else the defaults, and the body as JSON, whose schema
//! `request-schema` beneath the request prints, and whose every answer
//! `response-schema` states; see [`run`]. No program's document in
//! the root is worked on whole: each is read and written one setting
//! at a time, as its program's own type; see [`document`]. Five settings of the daemon's
//! are each read and written by themselves, with no JSON given —
//! `daemon port get|set`, `daemon idle_seconds get|set`,
//! `daemon admins get|add|delete`, `daemon identity get|set`,
//! `daemon postgres get|set` — and each one that writes is
//! refused while the daemon runs on the root; see
//! [`cli::setting`]. Every setting of the provider's is too —
//! `provider port get|set`, `provider identity get|set`,
//! `provider incoming get|add|delete`,
//! `provider outgoing get|add|delete`,
//! `provider podman registries get|add|delete` — by the same rules,
//! and `provider podman storage_path get|set|delete`, which moves
//! podman's data before it writes where it is, or deletes it, and
//! `provider podman image_cache_disk get|set`, and
//! `provider containers enabled|enable|disable` with its two
//! settings, and `provider volumes enabled|enable|disable` with
//! `fixed get|add|delete` and `stores get|capacity_used|add|edit|delete`, an edit
//! of a store's path moving the store and a delete deleting it, and
//! `provider images enabled|enable|disable` with `path get|set|delete`,
//! `capacity get|set` and `capacity_used`, and
//! `provider messages enabled|enable|disable` with its two numbers,
//! and `provider expose enabled|enable|disable` with its URL and its
//! port, `url get|set` and `port get|set`;
//! see [`cli::provider`]. The viewer's `port` and `redial` are read and
//! written a setting at a time too; see [`cli::viewer`]. Its daemons
//! are kept as the CLI's own are — `viewer daemons …`, `viewer default
//! get|set` — and it is started and stopped as the daemon and the
//! provider are, `viewer start [--daemon <name>] [--account <name>]`
//! and `viewer stop`. The CLI's own daemons are
//! a list too — `cli daemons get|add|delete`, `cli default get|set`
//! by a daemon's index, and after a daemon's index its `address`,
//! `identity`, `accounts` and `default` account, as
//! `cli daemons 0 accounts add` — see [`cli::own`]. The commands
//! `daemon start|stop` and `provider start|stop` start the program on
//! the root — its own
//! binary beside this one, spawned detached and waited for until it
//! holds the root's lock — and stop it, by one `POST /stop` on its
//! own port from this host, waited for until the lock is free; see
//! [`lifecycle`].

#[cfg(feature = "host")]
pub mod arguments;
#[cfg(feature = "host")]
pub mod cli;
#[cfg(feature = "host")]
pub mod config;
#[cfg(feature = "host")]
pub mod detach;
#[cfg(feature = "host")]
pub mod document;
pub mod jq;
#[cfg(feature = "host")]
pub mod lifecycle;
#[cfg(feature = "host")]
pub mod ours;
pub mod run;
