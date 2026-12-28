//! The container registered: its dependencies deployed, its
//! permissions held.

use diverge_sdk::provider::client::Registrar;
use diverge_sdk::shared::containers::dependencies::Template;
use diverge_sdk::shared::error::Error;
use diverge_sdk::shared::permission::Grant;

use super::{Answerer, Registration};
use crate::containers::deploy;

/// The one ask a provider makes before the container's id is out, answered in order:
///
/// 1. The permissions the container's program declared kept on the
///    answerer, an agent's or a tool's alike: what its `/civilization`
///    connections are served under for the run, and what the start
///    records on the container's row.
/// 2. Every dependency deployed as [`deploy`](crate::containers::deploy)
///    states, where the program declared any; the first that cannot be
///    is the run's error. A tool container declares none, and one that
///    does is refused there.
/// 3. The registration marked settled, or failed, whichever the two
///    steps came to: what the program's own asks of the civilization were
///    waiting on — see [`Answerer::settled`].
impl Registrar for Answerer {
    async fn register(&self, _id: String, dependencies: Vec<Template>, permissions: Vec<Grant>) -> Result<(), Error> {
        *self.permissions.lock().await = permissions;
        let deployed = match dependencies.is_empty() {
            true => Ok(()),
            false => deploy::deploy(self, dependencies).await,
        };
        // Rule 3.
        self.registration.send_replace(match deployed {
            Ok(()) => Registration::Settled,
            Err(_) => Registration::Failed,
        });
        deployed
    }
}
