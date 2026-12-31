//! The provider's life: start, serve, stop.

use std::path::PathBuf;
use std::pin::pin;
use std::sync::Arc;

use diverge_sdk::file_lock;
use diverge_sdk::identities::{KeySets, Own};
use futures_util::future::{self, Either};
use tokio::sync::watch;
use tokio::task::JoinSet;

use crate::config::Config;
use crate::host::authenticator::ProviderAuthenticator;

use super::{Base, Error, Provider, bind, dial, listen};

/// What a provider built on this crate does otherwise than the
/// provider's own configuration says: nothing, by default.
#[derive(Clone, Default)]
pub struct Options {
    /// The issuers every subject of which may dial the provider,
    /// besides the identities the configuration's `incoming` names:
    /// see
    /// [`admitting_issuers`](ProviderAuthenticator::admitting_issuers).
    pub issuers: Vec<String>,
    /// The base URL of an identity, where it is not the provider's
    /// own: see [`Base`].
    pub base: Option<Base>,
}

/// How long an issuer's key set is held where its answer names no
/// `max-age`.
const KEY_SETS: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// Run the provider on `config`, the file at `root`,
/// under `<root>/provider/`, until Ctrl-C or, on Unix, SIGTERM — or
/// until a loopback `POST /stop` on the port, which is the same stop
/// (see [`stop`](super::stop)). First
/// the root is locked — one provider per root, and a root another
/// provider holds refused at once, before anything on disk is swept or
/// started, naming the holder's id where it left one; the lock file is
/// emptied, and stamped with this process's id only once every port is
/// bound, so that a start that reads the id knows the provider is up; a lock file a dead provider left is
/// taken like any other, since the kernel let its lock go with it.
/// The provider's own identities are opened from the root's
/// identities, and an issuer's keys are cached for every handshake.
/// The stop is made, and the pieces are built around it by
/// [`Provider::start`]; one task per
/// peer of `outgoing` dials; the port is listened on — and, on a
/// provider with an `expose` section, the exposing port beside it — until
/// the signal or the route sends the stop, and then, in order: the
/// listener drains, and the exposing port's with it; every session, accepted or dialled, is dropped on
/// the same stop, so every socket closes; every dial task is ended;
/// every container of this provider is swept away; on
/// macOS and Windows the podman machine, which is the provider's own,
/// is stopped, so a provider that is not running leaves none running;
/// the provider is dropped — the registry's server and the machine's
/// tunnel with it; and the lock is let go, last. The signal is armed
/// only once the port is listened on, and the route exists only then
/// too, so a stop asked during a slow start is refused by the kernel,
/// not by the provider. A port that could not be bound is the error,
/// after the same sweep and the same stop of the machine.
pub async fn run(config: Config, root: PathBuf) -> Result<(), Error> {
    run_with(config, root, Options::default()).await
}

/// [`run`], with what `options` says otherwise.
pub async fn run_with(config: Config, root: PathBuf, options: Options) -> Result<(), Error> {
    let lock = root.join(diverge_sdk::provider::LOCK_FILE);
    let Some(held) = file_lock::try_exclusive(&lock).await.map_err(Error::Lock)? else {
        let holder = file_lock::holder(&lock).await.map_err(Error::Lock)?;
        return Err(Error::Locked { root, holder });
    };
    // What a provider that is gone left is not this one's word.
    held.write(Vec::new()).await.map_err(Error::Lock)?;
    let dir = root.join("provider");
    let port = config.port;
    let peers = config.outgoing.clone();
    let key_sets = KeySets::new(KEY_SETS).map_err(Error::KeySets)?;
    let own = Own::new(&root, config.identity.clone(), key_sets).await.map_err(Error::Identities)?;
    let authenticator = Arc::new(ProviderAuthenticator::new(own, config.incoming.clone()).admitting_issuers(options.issuers));
    let (stop, _) = watch::channel(false);
    let provider = Arc::new(Provider::start_with(config, dir, stop, authenticator, options.base).await?);
    let mut dials = JoinSet::new();
    for peer in peers {
        dials.spawn(dial(Arc::clone(&provider), peer));
    }
    // The provider's port and, on a provider that exposes, the
    // exposing port: both bound, and the lock file stamped, before
    // either is served; then one future, over when both are, and failed
    // as soon as either is.
    let listening = pin!(async {
        let (own, exposing) = future::try_join(bind(port), provider.bind_exposing()).await?;
        held.write(std::process::id().to_string().into_bytes()).await.map_err(Error::Lock)?;
        future::try_join(listen(Arc::clone(&provider), own, provider.stop.subscribe()), provider.expose(exposing, provider.stop.subscribe()))
            .await
            .map(|((), ())| ())
    });
    let signal = pin!(shutdown());
    let outcome = match future::select(listening, signal).await {
        Either::Left((outcome, _)) => outcome,
        Either::Right(((), listening)) => {
            provider.stop.send_replace(true);
            listening.await
        }
    };
    dials.shutdown().await;
    if let Some(deployer) = &*provider.deployer {
        deployer.sweep().await;
        deployer.stop_machine().await;
    }
    // `held` is let go as this returns, after everything declared below it.
    outcome
}

/// Resolves on Ctrl-C, and on Unix on SIGTERM too, which is what a
/// service manager sends.
async fn shutdown() {
    #[cfg(unix)]
    {
        let interrupt = pin!(async {
            let _ = tokio::signal::ctrl_c().await;
        });
        let terminate = pin!(async {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut terminate) => {
                    terminate.recv().await;
                }
                Err(_) => std::future::pending().await,
            }
        });
        future::select(interrupt, terminate).await;
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
