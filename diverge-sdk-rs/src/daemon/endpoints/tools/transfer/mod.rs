//! Copying a file or a directory out of a tool's container
//! into an agent, a tool or a volume, without the
//! client in between.
//!
//! A client names a tool — by its template and whose it is
//! — a path in it, and a
//! [`Destination`](crate::daemon::transfer::Destination); the daemon
//! copies what is at the path — a file, or every file under a directory
//! — to the destination on its own connections, and answers once that
//! it landed, that no tool is the one named or
//! nothing is at the path, that the destination names an agent, a
//! tool or a volume that is none, that a volume at
//! either end is held, forbidden, or that it failed, and the scope
//! finishes. The bytes never reach the client. What lands where is the
//! destination's to say. A tool whose container is not
//! running is deployed for the operation, and held up while it is
//! read; a tool that mounts its agent's files brings its agent's
//! container up with it, and such a tool its agent then has no longer is
//! `NotFound`. An agent or a
//! tool the destination names that is not running is started for the
//! operation and held up until it finishes, when its idle time begins.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the daemon answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
