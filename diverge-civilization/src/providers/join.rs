//! A provider's socket, made a connection the civilization uses.

use std::future::Future;
use std::net::IpAddr;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::Poll;

use diverge_sdk::civilization::agent_log::Identity;
use diverge_sdk::provider::endpoints::generation::client::execute::{self as state, ExecuteError as StateError};
use diverge_sdk::provider::endpoints::generation::client::request;
use diverge_sdk::provider::endpoints::info;
use diverge_sdk::provider::endpoints::info::server::response::Frame as Info;
use diverge_sdk::wire::client::handle::Handle;
use diverge_sdk::wire::connection::Connection;
use futures_util::future::{self, Either};

use super::provider::Different;
use super::{Error, Link, Shared, Source};
use crate::civilization::{Civilization, Kind};
use crate::pool::{Opened, Pool};

/// The version a provider must answer to be used: this crate's own,
/// read from the manifest at compile time. The civilization and the
/// provider are versioned with the SDK, which is the specification,
/// so an equal string is a provider speaking the civilization's protocol
/// and any other is one the civilization will not speak to.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The rest of a connection's life: its reader, run to the socket's
/// end.
pub type Reading = Pin<Box<dyn Future<Output = ()> + Send>>;

/// What a provider's socket came to.
pub enum Prepared {
    /// A connection of the civilization's version, to join the provider's
    /// pool.
    Usable(Opened<Link>),
    /// A provider of another version: used for nothing, and held or
    /// closed by [`hold_different`].
    Different {
        /// The connection's handle.
        handle: Handle,
        /// The rest of its life.
        reading: Reading,
        /// What the provider answered.
        info: Arc<Info>,
    },
}

/// Make `connection`, already past its handshake and made as `source`
/// says, a connection to the provider whose pool is `pool`: the one
/// way, whichever end dialled. The rules, in order:
///
/// 1. **The wire.** The socket is split into the SDK's client router
///    and handle, and the router is driven while each thing below is
///    asked. A socket that ends meanwhile is [`Error::Ended`].
/// 2. **The generation, first.** The civilization states the generation of
///    the pool's era, as it is now — see [`Stating`](super::Stating) —
///    before anything else is opened on the connection, so that
///    nothing is opened beside what an earlier era left. A provider
///    that answers it stale is [`Error::Stale`], and what the civilization
///    states next is raised.
/// 3. **The info.** The provider is asked its info, so that a socket
///    that is not a provider's never counts as one connected:
///    [`Error::Info`].
/// 4. **Another version.** A provider that answers a version that is
///    not the civilization's is [`Prepared::Different`], whether or not it
///    took the generation: a provider of another version may not know
///    the request.
/// 5. **The civilization's version.** A provider of the civilization's version
///    that did not take the generation is [`Error::Generation`]. One
///    that did is [`Prepared::Usable`]: the connection with what was
///    answered on it and the era it was made in, for the pool to enter
///    — which is where a connection whose info is not the pool's
///    others', or whose era is over, is refused.
/// 6. **Handed over empty.** The reader is driven until the finishes
///    of the two asks are read, so that nothing is open on the
///    connection when the pool takes it: one that joined with a
///    scope still counted would read as in use, and the pool would
///    open another beside it.
pub async fn prepare(connection: Connection, shared: &Shared, pool: &Arc<Pool<Link>>, source: Source) -> Result<Prepared, Error> {
    // Rule 1.
    let (handle, router) = Handle::open(connection, diverge_sdk::provider::endpoints::cancels);
    let mut reading: Reading = Box::pin(async move {
        let _ = router.run().await;
    });
    // Rule 2.
    let era = pool.era();
    let generation = shared.stating.of(era).await;
    let stated = driven(&mut reading, state::execute(&handle, &request::Frame { generation })).await.ok_or(Error::Ended)?;
    let untaken = match stated {
        Ok(()) => None,
        Err(StateError::Stale(current)) => {
            shared.stating.stale(&current).await;
            return Err(Error::Stale(current));
        }
        Err(error) => Some(error),
    };
    // Rule 3.
    let answer = driven(&mut reading, info::client::execute::execute(&handle)).await.ok_or(Error::Ended)?.map_err(Error::Info)?;
    let info = Arc::new(answer);
    // Rule 4.
    if info.version != VERSION {
        return Ok(Prepared::Different { handle, reading, info });
    }
    // Rule 5.
    if let Some(error) = untaken {
        return Err(Error::Generation(error));
    }
    // Rule 6.
    if !settled(&handle, &mut reading).await {
        return Err(Error::Ended);
    }
    Ok(Prepared::Usable(Opened {
        handle,
        reading,
        carries: Link { source, info },
        era,
    }))
}

/// `asked`, with the connection's reader driven meanwhile: its answer,
/// or `None` where the socket ended first.
async fn driven<F: Future>(reading: &mut Reading, asked: F) -> Option<F::Output> {
    let asked = pin!(asked);
    match future::select(asked, reading.as_mut()).await {
        Either::Left((answered, _)) => Some(answered),
        Either::Right(_) => None,
    }
}

/// The connection's reader driven until nothing is open on the
/// connection: whether it came to that, and not to the socket's end.
async fn settled(handle: &Handle, reading: &mut Reading) -> bool {
    std::future::poll_fn(|context| {
        if handle.open_scopes() == 0 {
            return Poll::Ready(true);
        }
        match reading.as_mut().poll(context) {
            Poll::Ready(()) => Poll::Ready(false),
            Poll::Pending if handle.open_scopes() == 0 => Poll::Ready(true),
            Poll::Pending => Poll::Pending,
        }
    })
    .await
}

/// A connection to a provider that answered `info`, a version that is
/// not the civilization's: held open and used for nothing, or closed. Why
/// the provider is not used, in a sentence. The rules:
///
/// 1. **One is held.** Where the provider has no connection the civilization
///    uses, and none of another version is held already, this one is:
///    its socket kept open, its reader driven so its end is seen, and
///    nothing opened on it, ever.
/// 2. **Nothing more is dialled while it is held.** The pool is told
///    to open nothing, so a provider of another version is not dialled
///    again and again; and it opens again when the connection ends,
///    which is when the provider may have become another version.
/// 3. **Any other is closed.** Beside connections the civilization uses, or
///    beside one held already, it is one too many; and a provider
///    that was ended meanwhile holds none. Held and told to open
///    nothing in one step, as the end of the one held is its being
///    let go and the pool's opening again: so one is never held with
///    the pool dialling, nor the pool held back with none.
/// 4. **The lists are told**, when one is held and when it ends: the
///    provider's status is `different_version` meanwhile.
pub async fn hold_different(civilization: &Arc<Civilization>, shared: &Arc<Shared>, pool: &Arc<Pool<Link>>, source: Source, handle: Handle, reading: Reading, info: Arc<Info>) -> String {
    let why = format!("the provider is of version {}, and the civilization of {VERSION}", info.version);
    let mut different = shared.different.lock().await;
    // Rule 3.
    if different.is_some() || pool.size() > 0 || pool.is_closed() {
        handle.close();
        return why;
    }
    // Rules 1 and 2.
    *different = Some(Different { info, source, handle });
    pool.block(why.clone()).await;
    drop(different);
    civilization.live.changed(Kind::Providers);
    let (civilization, shared, pool) = (Arc::clone(civilization), Arc::clone(shared), Arc::clone(pool));
    tokio::spawn(async move {
        reading.await;
        let mut different = shared.different.lock().await;
        different.take();
        pool.unblock().await;
        drop(different);
        // Rule 4.
        civilization.live.changed(Kind::Providers);
    });
    why
}

/// A socket the provider `identity` dialled the civilization on, from
/// `address`, past its handshake: made a connection of the provider's
/// pool. The rules:
///
/// 1. **Only a provider the civilization works with now.** One whose record
///    is not enabled has no pool, and its socket is dropped without a
///    word.
/// 2. **Made as every connection is**: see [`prepare`]. One that is
///    not made is dropped; a provider of another version is held, or
///    closed, by [`hold_different`].
/// 3. **Still admitted, once it has joined.** The record is read again
///    after the connection is in the pool, and one it no longer admits
///    from `address` is closed. A change of the record reads the book
///    first and then closes the connections it finds in the pool, and
///    this joins the pool first and then reads the book: one of the
///    two sees the other, so no connection a record stopped admitting
///    between its handshake and here goes on.
/// 4. **Nothing is served here.** The pool drives the connection from
///    its joining to its end.
pub async fn accepted(connection: Connection, identity: Identity, civilization: &Arc<Civilization>, address: IpAddr) {
    // Rule 1.
    let Some(provider) = civilization.live.provider_entry(&identity).await else {
        return;
    };
    let source = Source::Accepted(address);
    // Rule 2.
    match prepare(connection, &provider.shared, &provider.pool, source).await {
        Ok(Prepared::Usable(opened)) => {
            let Ok(number) = provider.pool.join(opened).await else {
                return;
            };
            // Rule 3.
            if !civilization.providers.admits(&identity, address) {
                provider.pool.close_where(|joined, _| joined == number).await;
            }
        }
        Ok(Prepared::Different { handle, reading, info }) => {
            hold_different(civilization, &provider.shared, &provider.pool, source, handle, reading, info).await;
            // Rule 3, for one that is held.
            if !civilization.providers.admits(&identity, address) {
                provider.shared.close_different(|held| held == source).await;
            }
        }
        Err(_) => {}
    }
}
