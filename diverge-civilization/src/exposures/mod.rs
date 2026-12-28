//! Exposures: a tool's frontend or API at a public URL, kept open on
//! a provider and answered here.
//!
//! What is to be exposed is named on a tool template — its
//! [`expose`](diverge_sdk::civilization::expose) — and what the civilization does about it is
//! here. [`sync`] makes what is open what the records want: one
//! `expose run` scope on a provider for each entry, held by a task of
//! its own for as long as it is wanted. Each request the provider
//! forwards on a scope is answered by sending it through the tool's
//! door, as a frontend request or an API request of the civilization's own
//! clients is — the tool started if it is down, and held up for the
//! request. What each entry came to is kept in [`Exposures`], which a
//! get and a list of the tool read. [`check`] is what a list of
//! entries is held to where it is named.
//!
//! The rules are stated once, on
//! [`expose`](diverge_sdk::civilization::expose), and each is kept by the
//! function its number is cited in.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod check;
mod serve;
mod sync;
mod table;
mod wanted;

pub use check::*;
pub use sync::*;
pub use table::*;
