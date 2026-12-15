//! Tool templates: what a tool is made from, held by its hash.
//!
//! A template is a
//! [`Template`]: everything about a tool that its image does not say of
//! itself — the image, what is added to its limits, the arguments, the
//! provider it runs on with the volumes it mounts, the files and
//! directories served into it, an agent's among them, and what it
//! exposes. What the image says — its
//! [`Mode`](crate::shared::containers::info::Mode), lazy or eager, and
//! its [`Scope`](crate::shared::containers::info::Scope), one tool per
//! agent or one for all — is no member of it. The id is the hash of the
//! template's canonical bytes, so the same template made twice is one
//! template.
//!
//! A template is made two ways, and is the same template either way: a
//! caller's [`create`], or an agent's program declaring it at its
//! registration, which makes it where the daemon has none. Nothing but
//! a [`delete`] removes one, however it was made. [`get`] answers one
//! by id; [`list`] lists them, narrowed; [`delete`] removes one no tool
//! is made from, and its `template` compartment of the database with
//! it, which nothing else removes; [`tag`] and [`untag`] change a
//! template's tags, which are the caller's and not in the template's
//! hash.
//!
//! A tool is made from a template by an agent having it, and by no
//! request: see [`tools`](super). An agent template and a tool template
//! are two namespaces: each family lists and deletes its own.

mod shown;

pub use shown::*;

pub use crate::shared::containers::dependencies::Template;

pub mod create;
pub mod delete;
pub mod get;
pub mod list;
pub mod tag;
pub mod untag;
