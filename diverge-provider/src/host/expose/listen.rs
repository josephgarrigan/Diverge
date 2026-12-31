//! The exposing port: every request forwarded to its exposure.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::UPGRADE;
use axum::response::Response;
use axum::serve::ListenerExt as _;
use diverge_sdk::shared::containers::frontend::request::Head;
use diverge_sdk::shared::mcp::KEY;
use tokio::net::TcpListener;
use tokio::sync::{oneshot, watch};

use super::forward::{Caller, forward};
use super::route;
use crate::host::serve::Error;
use crate::protocol::exposures::Exposures;
use crate::protocol::keepalive;

/// What every request on the exposing port is served with.
struct Listener {
    /// Every exposure open on the provider.
    exposures: Arc<Exposures>,
    /// The configured URL, with no trailing `/`: what every base URL
    /// begins with.
    url: String,
    /// The configured URL's own path, with no trailing `/`; empty
    /// where it has none.
    prefix: String,
}

/// `port` bound, on every interface.
pub async fn bind(port: u16) -> Result<TcpListener, Error> {
    TcpListener::bind(("0.0.0.0", port)).await.map_err(Error::ExposeBind)
}

/// Listen on `listener`, the exposing port, in plain HTTP, until `stop`
/// says so: every request at every path is one to an exposure, or to
/// nothing. `url` is the configured URL with no trailing `/`, and
/// `prefix` its path.
///
/// The rules:
///
/// 1. A request whose path is not an exposure's URL or beneath one —
///    see [`route`]: the configured URL's own path, where it has one,
///    and then the three segments — or names an exposure that is not
///    open, is answered `404`. A path without the URL's own path in
///    front is not read as one with it.
/// 2. A request to an exposure is sent to its connector with what
///    follows the exposure's path as its path, query included: `/`
///    where nothing follows.
/// 3. Every header named `diverge.network`, in any case, is removed
///    from the request before it is sent on. Every other header goes
///    as it came, in its order.
/// 4. A request not served is answered as the protocol's
///    [`expose::run`](diverge_sdk::provider::endpoints::expose::run)
///    states it, "A request not served". Before the response's head is
///    sent: `404` for rule 1 here, and `502` for an exposure
///    that is open and gave no response — its
///    connector declining, an `Error`, a frame that does not decode,
///    the exposure ended first. Each is a status with an empty body,
///    and no word of an `Error` is in it. After the head is sent: the
///    caller's connection closed, a switched one included, and no
///    status. The provider answers nothing else of its own, and a
///    request not served ends no exposure.
/// 5. No request is logged: the provider's log is of its connections.
///
/// When `stop` turns `true` the listener stops accepting and waits for
/// the requests in flight, each of which ends with its exposure — and
/// every exposure ends with its scope, which the same stop ends. Every
/// socket accepted has transport keepalive turned on, as the
/// provider's own port has.
pub async fn listen(exposures: Arc<Exposures>, url: String, prefix: String, listener: TcpListener, mut stop: watch::Receiver<bool>) -> Result<(), Error> {
    let listener = listener.tap_io(|socket| keepalive::keepalive(socket));
    let router = Router::new().fallback(serve).with_state(Arc::new(Listener { exposures, url, prefix }));
    axum::serve(listener, router)
        .with_graceful_shutdown(async move {
            let _ = stop.wait_for(|stopped| *stopped).await;
        })
        .await
        .map_err(Error::Serve)
}

/// One request: its exposure found, its head made, and the request
/// handed to a [`forward`] on a task of its own, whose response this
/// waits for. The task is the request's whole life: this future is
/// dropped when the caller hangs up before the head, which the task
/// reads as the caller gone.
async fn serve(State(listener): State<Arc<Listener>>, mut request: Request) -> Response {
    let uri = request.uri().clone();
    // Rule 1.
    let Some(route) = route(&listener.prefix, uri.path()) else {
        return status(StatusCode::NOT_FOUND);
    };
    let base = format!("{}/{}/{}", listener.url, route.issuer, route.subject);
    let Some(exposure) = listener.exposures.find(&base, route.path).await else {
        return status(StatusCode::NOT_FOUND);
    };
    let query = uri.query().map(|query| format!("?{query}")).unwrap_or_default();
    let head = Head {
        method: request.method().as_str().to_string(),
        // Rule 2.
        path: format!("{}{query}", if route.rest.is_empty() { "/" } else { route.rest }),
        // Rule 3.
        headers: request
            .headers()
            .iter()
            .filter(|(name, _)| !name.as_str().eq_ignore_ascii_case(KEY))
            .map(|(name, value)| (name.as_str().to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned()))
            .collect(),
    };
    // A request that asks to switch protocols keeps its connection for
    // the switch; any other has none to keep.
    let upgrade = request.headers().contains_key(UPGRADE).then(|| hyper::upgrade::on(&mut request));
    let (respond, response) = oneshot::channel();
    let caller = Caller {
        body: request.into_body().into_data_stream(),
        upgrade,
        respond,
    };
    tokio::spawn(forward(exposure, head, caller));
    // Rule 4.
    response.await.unwrap_or_else(|_| status(StatusCode::BAD_GATEWAY))
}

/// A response of `status` and nothing else.
pub(super) fn status(status: StatusCode) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    response
}
