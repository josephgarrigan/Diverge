//! The providers the civilization works with, kept as their records say.

use std::collections::HashSet;
use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::pin::Pin;
use std::sync::{Arc, Weak};

use diverge_sdk::civilization::lifecycle::Reason;
use diverge_sdk::wire::connection::Connection;
use diverge_sdk::wire::handshake::{self, Handshook};
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use diverge_sdk::shared::Identity;

use super::{Link, Prepared, Provider, Shared, Source, hold_different, keepalive, prepare, url};
use crate::containers::lifecycle::End;
use crate::civilization::Civilization;
use crate::pool::{Opened, Opener, Pool};
use crate::store::providers::Record;

/// How the civilization opens a connection to a provider it dials: what the
/// provider's [`pool`](crate::pool) opens each of its connections by.
/// The rules:
///
/// 1. **One open is one connection.** The record's address is read,
///    the socket connected, the handshake made as the connector — the
///    civilization's own token presented, the provider's verified against
///    its own issuer, and required to be exactly `identity` — and the
///    connection made the civilization's, by [`prepare`].
/// 2. **Nothing is timed.** The connect, the handshake and what
///    [`prepare`] asks each wait for as long as they take: no step has
///    a deadline. A provider that vanishes without closing is told by
///    the transport's own [`keepalive`], which ends the socket, and so
///    the open.
/// 3. **Why is said.** An open that fails says why, in the civilization's
///    words: what the pool keeps as the provider's status's `reason`
///    until a connection joins, and what begins its pause, in which
///    nothing is dialled.
/// 4. **Another version is no connection.** A provider of another
///    version is held, or closed, by [`hold_different`], and the open
///    failed.
/// 5. **Only while its record says so.** A record no longer enabled
///    and outgoing is an open that fails; the provider's pool is
///    closed by whoever changed the record.
pub struct Dial {
    /// The civilization, for as long as it runs.
    pub(super) civilization: Weak<Civilization>,
    /// The provider dialled.
    pub(super) identity: Identity,
    /// What every connection to it is made with.
    pub(super) shared: Arc<Shared>,
}

impl Opener<Link> for Dial {
    fn open<'a>(&'a self, pool: &'a Arc<Pool<Link>>) -> Pin<Box<dyn Future<Output = Result<Opened<Link>, String>> + Send + 'a>> {
        Box::pin(async move {
            let Some(civilization) = self.civilization.upgrade() else {
                return Err("the civilization is stopping".to_string());
            };
            // Rule 5.
            let Some(address) = civilization.providers.dials(&self.identity) else {
                return Err("the provider's record is not enabled and outgoing".to_string());
            };
            // Rule 1.
            let socket = keepalive::connect(&url(&address)).await.map_err(|error| format!("{address} could not be reached: {error}"))?;
            let ip = peer_ip(&socket);
            let expecting = civilization.authenticator.dialling(&self.identity);
            let Handshook { connection, .. } = handshake::connect(Connection::Outgoing(socket), &expecting, ip)
                .await
                .map_err(|error| format!("the handshake with {address} failed: {error}"))?;
            let source = Source::Dialled(ip);
            match prepare(connection, &self.shared, pool, source).await {
                Ok(Prepared::Usable(opened)) => Ok(opened),
                // Rule 4.
                Ok(Prepared::Different { handle, reading, info }) => Err(hold_different(&civilization, &self.shared, pool, source, handle, reading, info).await),
                Err(error) => Err(format!("{address} was connected to and not used: {error}")),
            }
        })
    }
}

/// Begin every provider an enabled record names: what the civilization does
/// once at start. One the civilization dials is dialled from here on; one
/// that dials the civilization is ready for what the listener accepts.
pub async fn start_all(civilization: &Arc<Civilization>) {
    for record in civilization.providers.all().iter() {
        if record.enabled {
            keep(civilization, record).await;
        }
    }
}

/// End every provider: the civilization is stopping. Every connection to
/// each is closed, and nothing is opened after.
pub async fn stop_all(civilization: &Arc<Civilization>) {
    for (identity, provider) in civilization.live.drain_providers().await {
        provider.end(civilization, &identity).await;
    }
}

/// The provider of `record`, which is enabled: the one the civilization has,
/// or one begun now.
async fn keep(civilization: &Arc<Civilization>, record: &Record) -> Arc<Provider> {
    let dialled = record.direction.dialled().is_some();
    civilization.live.keep_provider(&record.identity, || Provider::start(civilization, record.identity.clone(), dialled)).await
}

/// A change to `identity`'s record, committed and read into the
/// [`ProviderBook`](super::ProviderBook), taking effect on the
/// provider's connections: the one place a connection is closed for
/// its record. The rules:
///
/// 1. **A record not enabled, or gone, has no provider.** The provider
///    is taken out of what is live first, so nothing picks a
///    connection of it or opens one from then; every run on it is
///    told it is ending so — its log's `undeployed` carries `end`'s
///    reason, `provider_disabled` where none is given — and then every
///    connection to it is closed, whichever end dialled: its runs go
///    down as on the socket ending.
/// 2. **An enabled record has one.** Where the civilization has none for it
///    — the record was just made or enabled — one is begun: dialled,
///    or ready to be dialled in to.
/// 3. **An edit closes the connections it no longer admits, and only
///    those.** When `end` is given for a record still enabled, each
///    connection the provider dialled in on from an IP the record's
///    `ips` no longer contain is closed, every run that rides one of
///    them told first, with `end`'s reason. Every other connection
///    stays, and every run on it goes on. A connection the civilization
///    dialled is never closed by an edit.
///
/// One change takes effect at a time, each read off the book as it
/// then stands: whichever is applied last sees the records as they
/// are.
pub async fn reconcile(civilization: &Arc<Civilization>, identity: &Identity, end: Option<End>) {
    let _one = civilization.live.reconciling.lock().await;
    let Some(record) = civilization.providers.record(identity).filter(|record| record.enabled) else {
        // Rule 1.
        let Some(provider) = civilization.live.drop_provider(identity).await else {
            return;
        };
        end_runs(civilization, identity, end.unwrap_or(End::Unexpected(Reason::ProviderDisabled)), |_| true).await;
        provider.end(civilization, identity).await;
        return;
    };
    // Rule 2.
    let provider = keep(civilization, &record).await;
    // Rule 3.
    let Some(end) = end else {
        return;
    };
    let unadmitted = |source: Source| match source {
        Source::Accepted(ip) => !civilization.providers.admits(identity, ip),
        Source::Dialled(_) => false,
    };
    let closing: HashSet<u64> = provider.pool.carried().await.into_iter().filter(|(_, link)| unadmitted(link.source)).map(|(number, _)| number).collect();
    if !closing.is_empty() {
        end_runs(civilization, identity, end, |connection| closing.contains(&connection)).await;
        provider.pool.close_where(|number, _| closing.contains(&number)).await;
    }
    provider.shared.close_different(unadmitted).await;
}

/// Every run on the provider `identity` whose connection `on` picks
/// out, told it is ending as `end` says.
async fn end_runs(civilization: &Arc<Civilization>, identity: &Identity, end: End, on: impl Fn(u64) -> bool) {
    for run in civilization.live.agent_runs().await {
        if &run.provider == identity && on(run.connection) {
            run.end_as(end).await;
        }
    }
    for run in civilization.live.tool_runs().await {
        if run.provider == *identity && on(run.connection) {
            run.end_as(end).await;
        }
    }
}

/// The peer's address, off the TCP stream under the WebSocket. With
/// no TLS in this crate the stream is always the plain one; anything
/// else, and a stream that will not say, is the unspecified address.
pub fn peer_ip(socket: &WebSocketStream<MaybeTlsStream<TcpStream>>) -> IpAddr {
    match socket.get_ref() {
        MaybeTlsStream::Plain(stream) => stream
            .peer_addr()
            .map(|address| address.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
        MaybeTlsStream::Rustls(stream) => stream
            .get_ref()
            .0
            .peer_addr()
            .map(|address| address.ip())
            .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED)),
        _ => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
    }
}
