//! The `civilization`, `provider` and `viewer` commands: the program on
//! this host started, or stopped. The viewer is started and stopped
//! as the other two are, with the civilization and the account its start
//! names handed on to it, and its stop put to the loopback port its
//! own settings name.
//!
//! `diverge civilization start|stop`, `diverge provider start|stop`: the
//! [`Program`] is the civilization's or the provider's own binary beside
//! this one, and the root is the CLI's, handed to the program as
//! `--config <root>` so that both run on the one root this command
//! found.
//!
//! - [`start`] spawns the program detached — its stdin nothing, its
//!   stdout and stderr the program's log in the root — and ends once
//!   the program is up — it holds the root's lock, with its process id
//!   written in it, which it writes once its ports are bound — polling the lock file every 200 ms, since the programs
//!   announce nothing of their own. A root already held is refused
//!   with the holder's id; a program that exits first is reported
//!   with its log.
//! - [`stop`] puts `POST /stop` to the program's own port over a
//!   loopback socket — hand written over a TCP stream, see
//!   [`http::post`], the one file here not flattened, since its
//!   `stop` is not [`stop`] — and ends
//!   once the root's lock is free, polling it every 200 ms: the
//!   server's close is the accept and the lock let go is the
//!   completion, the whole of the program's teardown. The civilization's
//!   port is the default civilization's in `cli.yaml`, which must be on
//!   this host; the provider's is `provider.yaml`'s, read as the
//!   provider reads it — see [`port`]. `civilization.yaml` is never
//!   consulted.
//!
//! Neither command takes an account or an identity: the route is
//! honoured by the program for any loopback peer, and the lock file
//! is the operating system's. [`Error`] is why either could not be.
//!
//! Its own files are flattened into it, so everything is named
//! through this module and not through the file it lives in.

use std::path::Path;
use std::time::Duration;

use crate::arguments::Lifecycle;

mod beside;
mod error;
mod port;
mod program;
mod say;
mod start;
mod stop;

pub mod http;

pub use beside::*;
pub use error::*;
pub use port::*;
pub use program::*;
pub use say::*;
pub use start::*;
pub use stop::*;

/// How often the lock file is asked, by a start for the program to
/// hold it and by a stop for the program to let it go.
pub const POLL: Duration = Duration::from_millis(200);

/// Do `action` to `program` on `root`: see [`start`] and [`stop`].
pub async fn run(root: &Path, program: Program, action: Lifecycle) -> Result<(), Error> {
    match action {
        Lifecycle::Start => start(root, program, &[]).await,
        Lifecycle::Stop => stop(root, program).await,
    }
}
