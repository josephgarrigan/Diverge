//! One accepted socket, for its life.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Instant;

use diverge_sdk::wire::connection::Connection;
use diverge_sdk::wire::handshake::{self, Handshook};
use diverge_sdk::wire::server::received::Received;
use diverge_sdk::wire::server::session::Session;
use futures_util::StreamExt as _;
use tokio::sync::watch;
use tokio::task::JoinSet;

use super::agents::message::arrive;
use super::dispatch;
use super::relay::Relays;
use crate::containers::Inflight;
use crate::civilization::Civilization;
use crate::store::AccountId;
use crate::judge::{Admitted, Expected, Who};
use crate::providers;

/// Serve `connection` from `address` until it ends.
///
/// The first thing either end says is who it is: the
/// [`handshake`](diverge_sdk::wire::handshake), made here
/// as the connectee, since a client and a provider dial the one port
/// and open the one way, and which half of the wire the civilization holds
/// toward the socket is decided by what the verified identity is.
/// The [`CivilizationAuthenticator`](crate::judge::CivilizationAuthenticator)
/// verifies the connector's token and refuses an identity that is
/// neither an account nor an accepted provider, and a refusal — or a
/// store that could not be asked — is the connection closed without a
/// word. A provider admitted is handed to its pool —
/// [`accepted`](providers::accepted) — where the civilization is the caller,
/// beside every other connection of that provider's; a client
/// admitted is served here, as a client is.
pub async fn connection(connection: Connection, address: IpAddr, civilization: Arc<Civilization>) {
    let Ok(Handshook { connection, peer, .. }) = handshake::accept(connection, &civilization.authenticator.expecting(Expected::Admitted), address).await else {
        return;
    };
    match civilization.authenticator.admit(&peer).await {
        Ok(Some(Admitted::Provider(identity))) => providers::accepted(connection, identity, &civilization, address).await,
        Ok(Some(Admitted::Client(who))) => client(connection, who, civilization, None).await,
        _ => {}
    }
}

/// What a container's civilization connection holds of the container's run:
/// given to [`client`] for a connection a container opened, an
/// agent's or a tool's, and to nothing else. The rules:
///
/// 1. **Every scope holds the run.** Each request the container's
///    program puts to the civilization is counted in `scopes` from the
///    moment it is read until its task ends — answered, cancelled, or
///    its connection gone — whatever it asks, an endless stream
///    included: rule 6 of [`idle_tool`](crate::containers::idle_tool)
///    for a tool, rule 1 of [`idle`](crate::containers::idle) for an
///    agent. A container that wants to go idle ends its scopes.
/// 2. **A scope's end is a use.** `touched` is noted as it is counted
///    out, so the run's idle clock counts from there.
/// 3. **The count is the run's.** `scopes` is the one the run's
///    answerer holds and its run reads, so a scope is never counted
///    on another run of the same container.
#[derive(Debug, Clone)]
pub struct Held {
    /// The run's open civilization scopes.
    pub scopes: Arc<Inflight>,
    /// Where a use of the run's container is noted.
    pub touched: watch::Sender<Instant>,
}

/// Serve a client admitted as `who`, past its handshake, until the
/// socket ends.
///
/// The connection counts itself in as its account — a container's,
/// served under the grants its program declared, is no account's,
/// and with `held` each scope it opens holds the container up until
/// the scope ends — and every
/// scope the client opens is read as a request and handed to
/// [`dispatch`] on a task of its own, so a slow answer never holds
/// the socket; a frame that is not a request ends the connection.
/// A request for an agent is given its place in that agent's order
/// here first, as it is read and before its task is spawned or the
/// next request is read — see [`arrive`] — which is what it is
/// admitted in, whatever order the tasks' lookups finish in. No
/// other request is given one.
/// When the
/// socket is gone it is dropped first, which tells every scope still
/// being served that its feed has closed, and then every task still
/// answering is waited for, since an answer composed is an answer
/// sent, and the connection counts itself out.
pub async fn client(connection: Connection, who: Who, civilization: Arc<Civilization>, held: Option<Held>) {
    let mut session = Session::new(connection, diverge_sdk::civilization::endpoints::cancels);
    match &who {
        Who::Account(account) => {
            if civilization.live.enter(*account).await {
                connected_at(&civilization, *account).await;
            }
        }
        Who::Container(_) => {}
    }
    // The connection's closer: an account's may be told to close — see
    // `accounts disconnect` — and a container's has none.
    let connected = who.account();
    let (key, mut closing) = match connected {
        Some(account) => {
            let (key, closing) = civilization.live.open(account).await;
            (Some(key), closing)
        }
        None => (None, tokio::sync::watch::channel(false).1),
    };
    let mut scopes = JoinSet::new();
    // The relayed requests this connection reads, handed on in the
    // order they were read: see `Relays`.
    let relays = Relays::default();
    loop {
        let received = tokio::select! {
            received = session.next() => received,
            // Told to close: the session ends as when the socket drops.
            _ = closing.wait_for(|closing| *closing), if key.is_some() => break,
        };
        let Some(received) = received else {
            break;
        };
        while scopes.try_join_next().is_some() {}
        let Received::Request(payload, scope) = received else {
            break;
        };
        let arrival = arrive(&civilization, &payload).await;
        let relayed = relays.place(&payload).await;
        let civilization = Arc::clone(&civilization);
        let who = who.clone();
        // A tool's own scope holds the tool's run for the scope's
        // life, whatever it asks: counted in here, as the scope is
        // read, and out when its task ends, which is a use of the
        // container, so the idle clock counts from there.
        let using = held.as_ref().map(|held| held.scopes.enter_use(held.touched.clone()));
        scopes.spawn(async move {
            let _using = using;
            dispatch(scope, &payload, arrival, relayed, who, &civilization).await;
        });
    }
    drop(session);
    while scopes.join_next().await.is_some() {}
    if let (Some(account), Some(key)) = (connected, key) {
        civilization.live.close(account, key).await;
    }
    match &who {
        Who::Account(account) => {
            if civilization.live.leave(*account).await {
                connected_at(&civilization, *account).await;
            }
        }
        Who::Container(_) => {}
    }
}

/// Keep now as the account's `last_connected`: its first connection
/// began, or its last ended. A time that cannot be kept fails nothing.
async fn connected_at(civilization: &Civilization, account: AccountId) {
    if let Ok(mut conn) = civilization.store.acquire().await {
        let _ = crate::store::accounts::set_connected(&mut conn, account, chrono::Utc::now()).await;
    }
}
