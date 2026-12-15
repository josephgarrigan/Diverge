//! Downloading a file or a directory out of a tool.
//!
//! A client names a tool — by its template and whose it is
//! — and a path in it; the daemon sends what is there — a file, or
//! every file under a directory — one
//! [chunk](crate::daemon::download::Chunk) at a time, each a piece of
//! one file with the file's path relative to what was asked for, and
//! finishes; or answers that no tool is the one named, or that nothing is at the path, forbidden, or that it
//! failed, and finishes. A tool whose container is not
//! running is deployed for the operation, and held up while it is
//! read; a tool that mounts its agent's files brings its agent's
//! container up with it, and such a tool its agent then has no longer is
//! `NotFound`. Nothing else about the tool changes.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question is in [`client`] — and the daemon answers, so the answer is
//! in [`server`]. Neither side holds both halves of the exchange.

pub mod client;
pub mod server;
