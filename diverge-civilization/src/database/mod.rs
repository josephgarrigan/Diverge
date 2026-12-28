//! The database, served into every container: three compartments per
//! container, on any Postgres.
//!
//! The civilization keeps its records in one Postgres and serves that same
//! Postgres to its containers — its own, started beside it, or a
//! remote one at a URL — and asks of it as little as possible: Postgres
//! 16 or newer, and two privileges on the role the URL names,
//! `CREATEROLE` and `CREATEDB`. No superuser, no extension, no change
//! to its configuration. The server is the one civilization's: a second
//! civilization on it would name the same compartments, and is not served.
//!
//! A COMPARTMENT is one login role and one database of the same name,
//! owned by the role, on that server: `d`, then twenty-five base-36
//! digits of the hash of what the compartment is — see [`role_of`]. The role
//! owns the database and its `public`, where an unqualified name
//! lands, and may make schemas of its own and the extensions Postgres
//! trusts; no other role connects to it. A
//! container reaches three, and its connection names which by the
//! proxy's listener its driver dials, which the provider's channel
//! request carries: `instance`, the container's own;
//! `template`, every container's made from its template; `image`,
//! every container's of its image. Which those are for each kind of
//! container is [`Reached`]'s to state; a tool whose
//! image's scope is `template` has no `instance`. A compartment is
//! made by the first connection that names it — a container's, or a
//! client's own, opened from outside the container by a request of
//! [`postgres_compartments`](crate::serve::postgres::compartments) —
//! or early, by that family's create, and by nothing else:
//! until then it is on no record and has no role, and a container
//! that never names one of its three leaves that one unmade. Whoever
//! asks, there is one making, [`provisioned`], and one connection,
//! [`connect`], held by a [`Holder`]. The
//! making is its record and its role together, in one transaction
//! under the compartment's advisory lock — the role with a
//! SCRAM-SHA-256 verifier, a member of nothing, able to make no role
//! and no database, with no setting of its own — and then its
//! database, under the same lock, since no transaction may make one.
//! Every statement states what is to be, whatever was there: a role of
//! the name is put in the civilization's state however it is found. It is
//! removed, by [`remove`], with
//! what it is of — an agent's or a tool's own at the agent's or the
//! tool's delete, a template's at the template's — or, for a
//! dependency template's and for an image's, by a delete of its own,
//! see [`postgres_compartments`](crate::serve::postgres::compartments):
//! its record in the remover's transaction, its database and its role
//! once that is committed, by [`drop_pending`], which the civilization's
//! start also runs for a drop a crash cut short.
//! The role's password is the civilization's, minted in memory for the
//! civilization's life and never written anywhere, one per role whichever
//! container reaches it; nothing is ever handed to the container.
//!
//! A ROLE of a compartment is a login of the compartment's own: a
//! container's connection names one by its startup message's user —
//! [`POSTGRES_USER`](diverge_sdk::container_proxy::inside::POSTGRES_USER)
//! is the owner, any other name
//! [`role_error`](diverge_sdk::container_proxy::inside::role_error)
//! passes is one — and it is the compartment's role, `_`, and the
//! name, see [`member_of`]. It is made by its first connection, once
//! among however many arrive at once, by [`member_provisioned`], with
//! the right to connect and nothing else: what it may do is the
//! owner's to grant, and the owner is a member of it, so whatever it
//! makes is the owner's to change. It is dropped with its compartment.
//!
//! A CONNECTION a container opens arrives on its run scope as a pair
//! of channels, raw pgwire, the first naming the database. The civilization
//! answers the container's handshake itself — an `SSLRequest` is
//! answered `N`, the startup message read for its parameters alone,
//! `AuthenticationOk` sent, since the loopback is the trust boundary —
//! and performs its own toward the database as the compartment's
//! role, in its database: the URL's server dialled, TLS by its
//! `sslmode` as libpq reads it, a startup message of the civilization's
//! naming the role and its database, with the container's parameters
//! passed through, and whatever the server asks answered —
//! SCRAM-SHA-256, md5, or cleartext over TLS alone — through the
//! `postgres-protocol` crate. What the database said at its
//! handshake, every `ParameterStatus`, the `BackendKeyData` and
//! `ReadyForQuery`, is forwarded to the container as it was; after
//! that every message either way is relayed whole and unread. A
//! `CancelRequest` is sent on for a backend key the same container's
//! session was given, and dropped for any other. Either end ending
//! ends the other.
//!
//! [`Target`] is what the civilization knows of its server; [`reached`]
//! and [`role_of`] name a container's compartments;
//! [`provision`] is the statements; [`Scope`] is a role's password in
//! memory and the role made once per civilization life; [`connect`] is one
//! connection, handshake to end. Not guaranteed, as the design says:
//! the names of every database and role are in the server's catalog,
//! which every connection reads, and the server's resources are
//! shared.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod holder;
mod scope;
mod scopes;
mod target;

pub mod connect;
pub mod provision;

pub use holder::*;
pub use scope::*;
pub use scopes::*;
pub use target::*;
