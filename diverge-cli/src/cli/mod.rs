//! The program, running: the configuration resolved, the command
//! done.
//!
//! [`run`] is the whole of it — [`own`] the CLI's own civilizations,
//! [`viewer`] the viewer's `civilization`, [`setting`] the civilization's `port`, `idle_seconds`,
//! `filesystem_identities`, `admins`,
//! `identity`, `postgres` and `connections`, [`provider`] the provider's `port`,
//! `identity`, `incoming`, `outgoing` and `podman registries`,
//! [`identities`] the `identities` command,
//! [`lifecycle`](crate::lifecycle) the `civilization` and `provider`
//! commands' — and [`Error`] why it could not be. A
//! run prints nothing of its own but the one line a start or a stop
//! says: the one report a failed run gets is the error `main`
//! returns.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod error;
mod run;

mod print;

pub mod identities;
pub mod identity_diverge_network;
pub mod own;
pub mod provider;
pub mod setting;
pub mod update;
pub mod viewer;

pub use error::*;
pub use run::*;
