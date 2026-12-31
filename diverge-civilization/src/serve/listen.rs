//! The port, and the WebSocket accepted on it.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::State;
use axum::extract::connect_info::ConnectInfo;
use axum::extract::ws::WebSocketUpgrade;
use axum::response::{IntoResponse, Response};
use axum::serve::ListenerExt as _;
use diverge_sdk::file_lock::Held;
use diverge_sdk::wire::connection::Connection;
use tokio::net::TcpListener;
use tokio::sync::watch;

use super::{Error, connection, stop_route};
use crate::civilization::Civilization;
use crate::providers::keepalive;

/// Listen on `port`, on every interface, until `stop` says so; every
/// WebSocket upgrade at any path but `/stop` is one [`connection`]
/// served with `civilization`, and a `POST /stop` is the civilization's own
/// [`stop`](super::stop), the one request that is not the wire. When
/// `stop` turns `true` the listener stops accepting, closes what is
/// idle and waits for the requests in flight; the WebSocket sessions
/// live in detached tasks and end with the process. A port that could
/// not be bound is [`Error::Bind`]. The port bound, the root's lock,
/// `held`, is stamped with this process's id: the civilization is up, and
/// nothing before this said so. A listener that stopped on its
/// own is [`Error::Serve`]. Every socket accepted has transport
/// keepalive turned on as it is accepted — see [`keepalive`] — so a
/// peer that vanished without a close is a connection that ends, and
/// every scope it had open ends with it.
pub async fn listen(port: u16, held: &Held, mut stop: watch::Receiver<bool>, civilization: Arc<Civilization>) -> Result<(), Error> {
    let listener = TcpListener::bind(("0.0.0.0", port)).await.map_err(Error::Bind)?.tap_io(|socket| keepalive::keepalive(socket));
    held.write(std::process::id().to_string().into_bytes()).await.map_err(Error::Lock)?;
    let router = Router::new()
        .route("/stop", axum::routing::post(stop_route::stop))
        .fallback(accept)
        .with_state(civilization);
    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(async move {
            let _ = stop.wait_for(|stopped| *stopped).await;
        })
        .await
        .map_err(Error::Serve)
}

/// Upgrade, and serve the socket for its life.
async fn accept(
    State(civilization): State<Arc<Civilization>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    upgrade: WebSocketUpgrade,
) -> Response {
    diverge_sdk::wire::connection::sized(upgrade)
        .on_upgrade(move |socket| connection(Connection::Incoming(socket), peer.ip(), civilization))
        .into_response()
}
