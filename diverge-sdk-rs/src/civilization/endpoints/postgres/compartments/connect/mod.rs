//! One Postgres connection into a compartment, held for as long as
//! the scope is open.
//!
//! A client names a compartment; the civilization dials its database as the
//! compartment's role and sends on what the database says, as bytes,
//! until either end closes — or answers that nothing is the one
//! named, forbidden, or that it failed, and finishes. The connection
//! is the scope: while it is open the client writes what it has to
//! say on channels, and its close — or the client gone — ends the
//! session.
//!
//! # The bytes are Postgres's own
//!
//! What crosses is the PostgreSQL frontend and backend protocol,
//! version 3, unread and unframed: any bytes of it in any piece. It is
//! the connection a container's driver is given, served by the same
//! code, and it begins where that one does. The rules:
//!
//! 1. **The client begins with a startup packet**, as a driver does.
//!    An `SSLRequest` or a `GSSENCRequest` before it is answered `N`:
//!    the scope is the secured channel already.
//! 2. **The database the startup packet names is not read.** The
//!    request named the compartment. Its other parameters are passed
//!    on to the database.
//! 3. **The civilization answers `AuthenticationOk` itself**, with no
//!    password asked: the grant is what admitted the client. It then
//!    sends what the database said at its own handshake — every
//!    `ParameterStatus`, the `BackendKeyData`, `ReadyForQuery` — and
//!    from there relays every message either way, whole and unread.
//! 4. **A failure before the relay is Postgres's own `ErrorResponse`**,
//!    in the bytes, and then the finish: a database that cannot be
//!    dialled, a role or a database that cannot be made.
//! 5. **A `CancelRequest` is a connect of its own**, as it is a
//!    connection of its own to Postgres: a scope whose first packet is
//!    one. It is sent on for a backend key a session of the same
//!    caller was given, dropped for any other, and answered by the
//!    finish alone.
//!
//! # Which compartment, and whether it is there
//!
//! In order:
//!
//! 1. `Forbidden` with no `connect` grant at all.
//! 2. A compartment on record is reached as it is — one whose agent,
//!    tool or template is gone among them, for as long as it is on
//!    record. `Forbidden` where the grants do not reach it.
//! 3. A compartment not on record is made by this connection, as
//!    [`create`](super::create) makes one: `NotFound` where what it
//!    would be of is not there, `Forbidden` where the grants do not
//!    reach what it would be.
//! 4. Else the connection, until either end closes. While it is open
//!    it is listed among the database's open connections, by who
//!    opened it, and a [`delete`](super::delete) of the compartment
//!    answers `InUse`.
//!
//! The role owns its database and nothing outside it, and no other
//! role may connect to that database: a connection reaches one compartment's
//! database, and no other's.
//!
//! Split by who SENDS: the request and the channels are in [`client`],
//! what the database says in [`server`].

pub mod client;
pub mod server;
