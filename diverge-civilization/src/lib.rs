//! The Diverge civilization: the server of the civilization protocol.
//!
//! A civilization is what a client of the civilization protocol —
//! [`diverge_sdk::civilization`] — asks for agents, tools, providers,
//! accounts, roles and the database. The SDK
//! defines every request and every answer, and the frame-level
//! server, [`diverge_sdk::wire::server`], that reads scopes off a
//! socket; what it does not hold is the civilization itself — the judgment
//! of who is asking, the records of what exists, and the doing — and
//! this crate is where that goes. `ARCHITECTURE_1.md` in `reports/`
//! is the whole of it in one page; this is what of it exists.
//!
//! # What serves today
//!
//! Every request of the wire: the fourteen over accounts and roles,
//! the four over the providers and the remote civilizations the
//! configuration names, the twelve over the two template families,
//! the twelve over agents — their messages, and the files of their
//! containers — the fourteen over tools, attachments
//! and their containers' files, the one that reads
//! an agent's or a tool's log, and the two over the database —
//! are served as the wire states them, and every connection is
//! judged. A file or a
//! directory moves between containers on
//! the civilization's own connections, [`transfers`]. An agent's container runs on
//! a provider from its first message and stops after `idle_seconds`
//! unused — active being a loop running or a call in flight, and
//! nothing else; a tool's runs while a container of the civilization's uses
//! it, and not a moment longer; an agent's declared dependencies are deployed the moment
//! its container asks, tools of its own for its container's life;
//! the provider's asks on a run — the container's `/civilization`
//! connections, its tool calls, its dependencies — are
//! answered by [`containers`]; its database
//! connections each reach one of its three compartments — its own,
//! its template's or its image's, as the connection names — the
//! handshake the civilization's and the rest relayed unread, by
//! [`database`]. Every connection
//! opens with the [`handshake`](diverge_sdk::wire::handshake): each
//! end presents its own token, and the civilization presents that of its
//! one `identity`, whatever issuer the other end's is from. The
//! providers are records in
//! the civilization's database, each by its identity, incoming or outgoing,
//! enabled or not, changed through the civilization's own `providers`
//! endpoints — and a provider is served the same whichever end
//! dialled, over a [`pool`] of connections to it, any number at
//! once; an outgoing one's are opened by the civilization while its record
//! says so; on every
//! connection the civilization is the caller of the provider protocol,
//! [`providers`]. A client is an account: an `(issuer, subject)` the
//! civilization holds, and none by default. Another civilization is a record too,
//! and is dialled at the address its record names, as a client of
//! it, [`civilizations`] — one of this civilization's identities one of its accounts
//! — over a [`pool`] of connections kept to it, each use a scope on
//! one of them: a
//! request relayed, an image looked for. No provider carries any of
//! it. A civilization that reaches this one dials it the same way, and is
//! admitted as any client is. The records live in the one Postgres
//! the civilization runs on — its own, started beside it, or a remote one,
//! as its `civilization.yaml` says, [`config`] — in a schema of the civilization's,
//! [`store`]; who a
//! connection is and what each request may do is [`judge`]; what is
//! live and shared is [`civilization`]; the local Postgres is [`postgres`];
//! the connections to providers are [`providers`]; what every file
//! movement is made of is [`content`]; every agent's
//! and every tool's log is [`logs`]', in the same database as the
//! records; what runs, and
//! everything that runs through it, is [`containers`];
//! and [`serve`] is the civilization running: the port bound, every
//! connection read, every request dispatched, and the stop.
//!
//! # The first connection
//!
//! Nothing is seeded. An account is an `(issuer, subject)` the
//! database holds, and a fresh database holds none, so a civilization with
//! no account admits no client and a civilization with no accepted provider
//! admits no provider: by default the civilization accepts no connection at
//! all. The first accounts are its administrators: every identity
//! `civilization.yaml`'s `admins` names is made an account at the start, if
//! it is none, and holds every grant while it is named, as
//! [`store::accounts::sync_admins`] states.
//!
//! # The directory
//!
//! The root the civilization finds — `--config <dir>`, else `DIVERGE_CONFIG`,
//! else `~/.diverge/` — holds its `civilization.yaml` and the identities
//! signed in on this host. Everything else the civilization keeps is in its
//! database, the logs among it: a civilization on a remote one keeps nothing
//! more here, and one that runs its own keeps that under
//! `<root>/civilization/postgres/`, the local cluster's own directory.

pub mod commands;
pub mod config;
pub mod containers;
pub mod content;
pub mod civilization;
pub mod civilizations;
pub mod images;
pub mod integrity;
pub mod database;
pub mod exposures;
pub mod judge;
pub mod logs;
pub mod pool;
pub mod postgres;
pub mod providers;
pub mod requests;
pub mod serve;
pub mod store;
pub mod transfers;
