//! The one `civilization.yaml` the civilization reads.
//!
//! - `--config <dir>`, else `DIVERGE_CONFIG`, else `~/.diverge/`,
//!   names the ROOT, created if absent — see [`root`]. The root is
//!   one directory for every Diverge program on the host, each with
//!   its own document in it and its own directory under it: the
//!   civilization keeps its state under `<root>/civilization/`, and its Postgres
//!   under `<root>/civilization/postgres/`.
//! - `<root>/civilization.yaml` is read if present; absent means the
//!   built-in defaults, [`Config::default`]. No other name or
//!   extension is looked for — see [`load`].
//! - [`Config`] is the document; [`Postgres`] its `postgres`, which
//!   says which database the civilization runs on and, for its own, what
//!   the cluster is given — handed to `diverge-postgres` as arguments
//!   when the civilization starts it, which reads no document;
//!   [`Connections`] its `connections`, which says how many
//!   connections the civilization keeps to one peer and how much one
//!   carries before it counts as full. A key the
//!   document does not have is refused, so a misspelled setting is
//!   refused rather than ignored.
//!
//! ```yaml
//! port: 14980
//! identity:
//!   issuer: https://auth.example.com
//!   subject: civilization-1
//! filesystem_identities: true
//! admins:
//!   - issuer: https://auth.example.com
//!     subject: alice
//! postgres:
//!   kind: local
//!   max_connections: 8192
//! idle_seconds: 10
//! connections:
//!   min: 1
//!   max: 128
//!   frames_in: 128
//!   frames_out: 128
//!   bytes_in: 125000
//!   bytes_out: 125000
//! ```
//!
//! [`Error`] is why the root or the file could not be used.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

mod config;
mod connections;
mod error;
mod load;
mod postgres;
mod root;

pub use config::*;
pub use connections::*;
pub use error::*;
pub use load::*;
pub use postgres::*;
pub use root::*;
