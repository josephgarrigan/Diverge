//! The loop, run: `POST /run`, its chunks relayed, and the proxy's
//! word before that a loop began.

use std::sync::Arc;

use diverge_sdk::container_proxy::inside::agent::run::request::Request;
use diverge_sdk::container_proxy::outside::endpoints::agents::begin::server::response::{ACTIVE, CHUNK, TOO_LARGE};
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::error::Error;
use reqwest::header::CONTENT_TYPE;
use tokio::sync::oneshot;

use super::{Event, Events};
use crate::program::{Failed, refused, status_error};
use crate::proxy::Proxy;

/// Start one run on `request` — chat messages, one structured
/// decision, or nothing, the program's own — on a task of its own: what comes back
/// is the `2xx` response whose body is the run, or the error — a
/// non-`2xx` in the agent's server's own words, or a server that
/// could not be reached. The driver reads it when it arrives and
/// never waits on it.
pub fn start(proxy: Arc<Proxy>, request: Request) -> oneshot::Receiver<Result<reqwest::Response, Failed>> {
    let (sender, receiver) = oneshot::channel();
    tokio::spawn(async move {
        let body = match serde_json::to_vec(&request) {
            Ok(body) => body,
            Err(error) => {
                let _ = sender.send(Err(Failed::Error(Error(serde_json::json!({
                    "kind": "agent",
                    "error": format!("the messages did not serialize: {error}"),
                })))));
                return;
            }
        };
        let response = proxy
            .upstream
            .http()
            .post(proxy.upstream.url("/run"))
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await;
        let started = match response {
            Err(error) => Err(Failed::Error(refused(&error))),
            Ok(response) if !response.status().is_success() => Err(status_error(response).await),
            Ok(response) => Ok(response),
        };
        let _ = sender.send(started);
    });
    receiver
}

/// Relay the loop, on a task of its own: first the proxy's own word
/// that the loop began, `Active`, one byte; then every event's data
/// out on the begin scope's main stream as one `Chunk`, its JSON as
/// the agent's server wrote it, nothing set under its `_meta` — the
/// messages' user parts first, then whatever the agent says — until
/// the stream ends — cleanly, or by dying — which is the loop over,
/// said to the driver, which writes `Inactive`. The word that the
/// loop began is the proxy's alone: the agent's server produces
/// chunks, every one under the chunk's tag, so nothing it writes is
/// read as it. Nothing is said about HOW the loop ended: a loop that
/// failed already said so in a fatal notification chunk. `after` is
/// the last loop's word still on its way, which goes first.
pub fn relay(mut response: reqwest::Response, scope: Arc<ScopeHandle>, after: Option<tokio::task::JoinHandle<()>>) -> oneshot::Receiver<()> {
    let (sender, receiver) = oneshot::channel();
    tokio::spawn(async move {
        if let Some(after) = after {
            let _ = after.await;
        }
        scope.send_response(&[ACTIVE]).await;
        let mut events = Events::default();
        while let Ok(Some(piece)) = response.chunk().await {
            for event in events.read(&piece) {
                match event {
                    // The chunk's tag, then its JSON as the agent's
                    // server wrote it.
                    Event::Data(chunk) => {
                        let mut bytes = Vec::with_capacity(1 + chunk.len());
                        bytes.push(CHUNK);
                        bytes.extend_from_slice(&chunk);
                        scope.send_response(&bytes).await;
                    }
                    // One over the limit is not sent, and is said not
                    // to be.
                    Event::TooLarge => scope.send_response(&[TOO_LARGE]).await,
                };
            }
        }
        let _ = sender.send(());
    });
    receiver
}
