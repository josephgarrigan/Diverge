//! The civilization's life: start, listen, stop.

use std::path::PathBuf;
use std::pin::pin;
use std::sync::Arc;

use crate::config::Config;
use crate::judge::CivilizationAuthenticator;
use diverge_sdk::file_lock;
use diverge_sdk::identities::{Identities, KeySets};
use diverge_sdk::shared::Identity;
use futures_util::future::{self, Either};
use tokio::sync::watch;

use super::{Error, listen};
use crate::containers;
use crate::civilization::Civilization;
use crate::database;
use crate::postgres;
use crate::providers;
use crate::store;

/// How long an issuer's key set is held where its answer names no
/// `max-age`.
const KEY_SETS: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// Run the civilization on `config`, the file at `root`, until Ctrl-C or, on Unix, SIGTERM — or until a
/// loopback `POST /stop` on the port, which is the same stop (see
/// [`stop`](super::stop)).
///
/// In order: the root is locked — one civilization per root, and a root
/// another civilization holds refused at once, before anything is made or
/// started, naming the holder's id where it left one; the lock file is
/// emptied, and stamped with this process's id only once the port is
/// listened on, so that a start that reads the id knows the civilization
/// is up; a lock file a dead civilization left is
/// taken like any other, since the kernel let its lock go with it —
/// the database the configuration names is
/// started, or named, the root's identities opened before it where the
/// configuration has them used; the store is opened on it, its schema applied; the accounts the configuration
/// names are made its administrators, and no other; what a civilization that ended
/// without stopping left is made whole — the logs with no owner, the
/// runs the others still hold deployed: see
/// [`integrity`](crate::integrity) — before anything is live; the
/// civilization is built, its stop made here so the signal and the route
/// send on the one sender; the port is listened on until the
/// signal or the route sends the stop, every provider the
/// civilization's enabled, outgoing records name dialled meanwhile; the listener drains; every container run
/// is stopped; the dials are ended, and their connections with them;
/// the database that was started is stopped; and the lock is let go,
/// last. The signal is armed only once the port is listened on, and
/// the route exists only then too, so a stop asked during a slow
/// start is refused by the kernel, not by the civilization. A store that
/// cannot be opened stops the database it just started before the
/// error is returned. The database that was started ending by itself is
/// a stop too, and an error.
pub async fn run(config: Config, root: PathBuf) -> Result<(), Error> {
    let lock = root.join(diverge_sdk::civilization::LOCK_FILE);
    let Some(held) = file_lock::try_exclusive(&lock).await.map_err(Error::Lock)? else {
        let holder = file_lock::holder(&lock).await.map_err(Error::Lock)?;
        return Err(Error::Locked { root, holder });
    };
    // What a civilization that is gone left is not this one's word.
    held.write(Vec::new()).await.map_err(Error::Lock)?;
    let key_sets = KeySets::new(KEY_SETS).map_err(Error::KeySets)?;
    let files = match config.filesystem_identities {
        true => Some(Identities::open(&root).await.map_err(Error::Identities)?),
        false => None,
    };
    let (mut postgres, url) = postgres::start(&config.postgres, &root).await.map_err(Error::Postgres)?;
    let store = match store::open(&url, postgres.is_local()).await {
        Ok(store) => store,
        Err(error) => {
            postgres.stop().await;
            return Err(Error::Store(error));
        }
    };
    // Before anything reads an account.
    if let Err(error) = sync_admins(&store, &config.admins).await {
        postgres.stop().await;
        return Err(Error::Store(error));
    }
    // Before the civilization is built, and so before any provider is
    // dialled or the port listened on: nothing is live beside a log
    // that is not whole.
    if let Err(error) = crate::integrity::run(&store).await {
        postgres.stop().await;
        return Err(Error::Integrity(error));
    }
    let database = match database::Target::parse(&url, postgres.is_local()) {
        Ok(database) => database,
        Err(error) => {
            postgres.stop().await;
            return Err(Error::Database(error));
        }
    };
    // What a crash left of a compartment's drop is finished before
    // anything is live. One that fails stays to be dropped, and the
    // next delete or start tries it again: a compartment that will not
    // drop does not keep the civilization from starting.
    let _ = database::drop_pending(&store, &database).await;
    let (stop, _) = watch::channel(false);
    let book = match providers::ProviderBook::load(&store).await {
        Ok(book) => Arc::new(book),
        Err(error) => {
            postgres.stop().await;
            return Err(Error::Store(error));
        }
    };
    let authenticator = match CivilizationAuthenticator::new(config.identity.clone(), key_sets, files, Arc::clone(&book), store.clone()) {
        Ok(authenticator) => Arc::new(authenticator),
        Err(error) => {
            postgres.stop().await;
            return Err(Error::Identities(error));
        }
    };
    let civilization = Arc::new(Civilization::new(
        store,
        authenticator,
        book,
        std::time::Duration::from_secs(config.idle_seconds),
        config.connections,
        database,
        stop,
    ));
    providers::start_all(&civilization).await;
    if let Err(error) = crate::civilizations::start_all(&civilization).await {
        postgres.stop().await;
        return Err(Error::Store(error));
    }
    // A request lives with its creator's scope, and no scope outlives
    // the civilization that served it: every row a civilization left is gone.
    let cleared = match civilization.store.acquire().await {
        Ok(mut conn) => crate::store::requests::clear(&mut conn).await,
        Err(error) => Err(error),
    };
    if let Err(error) = cleared {
        postgres.stop().await;
        return Err(Error::Store(error));
    }
    // What every tool exposes, asked for before any tool is started:
    // a tool is started only with every exposure of its open.
    crate::exposures::sync(&civilization, None).await;
    if let Err(error) = containers::eager::boot(&civilization).await {
        postgres.stop().await;
        return Err(Error::Store(error));
    }
    let listening = pin!(listen(config.port, &held, civilization.stop.subscribe(), Arc::clone(&civilization)));
    let outcome = {
        let signal = pin!(shutdown());
        let lost = pin!(postgres.ended());
        match future::select(listening, future::select(signal, lost)).await {
            Either::Left((outcome, _)) => outcome,
            Either::Right((Either::Left(_), listening)) => {
                civilization.stop.send_replace(true);
                listening.await
            }
            // Nothing can be asked of the civilization, or kept, without
            // its database, and no other will come: it stops, and says
            // why. The next start starts one, and closes the runs that
            // could not be.
            Either::Right((Either::Right(_), listening)) => {
                civilization.store.close();
                civilization.stop.send_replace(true);
                let _ = listening.await;
                Err(Error::Postgres(postgres::Error::Lost))
            }
        }
    };
    containers::stop_all(&civilization).await;
    providers::stop_all(&civilization).await;
    crate::civilizations::stop_all(&civilization).await;
    // What the database would not take before, tried once more. What it
    // still will not is let go, as at a crash: the next start closes
    // every run whose log is cut short.
    civilization.logs.flush().await;
    postgres.stop().await;
    // `held` is let go as this returns, after everything declared below it.
    outcome
}

/// The configuration's administrators settled in the store, whole or not
/// at all: see [`sync_admins`](store::accounts::sync_admins).
async fn sync_admins(store: &store::Store, admins: &[Identity]) -> Result<(), store::Error> {
    let mut tx = store.begin().await?;
    store::accounts::sync_admins(&mut tx, admins).await?;
    tx.commit().await?;
    Ok(())
}

/// Resolves on Ctrl-C, and on Unix on SIGTERM too, which is what a
/// eager tool manager sends.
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

