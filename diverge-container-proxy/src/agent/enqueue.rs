//! A batch for the agent: the server's enqueue channel, and the head
//! of the queue handed to the run in flight.

use std::sync::Arc;

use diverge_sdk::container_proxy::inside::agent;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::containers::enqueue::request::{Item, Request};
use diverge_sdk::shared::containers::enqueue::response;
use diverge_sdk::shared::error::Error;
use reqwest::StatusCode;
use reqwest::header::CONTENT_TYPE;
use tokio::sync::oneshot;
use tokio::task::AbortHandle;

use super::{Batch, Cmd};
use crate::encode::encoded;
use crate::program::status_error;
use crate::proxy::Proxy;
use crate::reply::reply;

/// Serve one enqueue channel: the batch goes to the driver, whole and
/// in its order, and the channel is answered with its fate — every
/// message's alike — whenever that is known: one frame, then the
/// finish. Nothing times it out. A driver that is gone, or one that
/// never was, is the finish with nothing before it.
///
/// Not an `async fn`: the batch goes to the driver HERE, as the
/// channel is read, and only the wait is the task's — so a batch is
/// with the driver before any channel the server opens after it is
/// read, whatever order their tasks run in. Where it stands in the
/// queue is its `index`'s to say, which the driver reads.
pub fn enqueue(proxy: Arc<Proxy>, scope: Arc<ScopeHandle>, channel: u32, request: Request) -> impl Future<Output = ()> + Send + 'static {
    let (fate, heard) = oneshot::channel();
    let Request { index, item } = request;
    let sent = proxy
        .commands()
        .is_some_and(|commands| commands.send(Cmd::Enqueue(index, Batch { item, fate })).is_ok());
    async move {
        if !sent {
            reply(&scope, channel, None).await;
            return;
        }
        let payload = match heard.await {
            Ok(fate) => encoded(&response::Frame::from(fate)),
            Err(_) => None,
        };
        reply(&scope, channel, payload).await;
    }
}

/// What one `POST /enqueue` came to, every batch it carried and every
/// message in them alike.
pub enum Outcome {
    /// `204`: the program has the item, on its own queue — chat to
    /// take at its next seam as one user turn, a decision to answer
    /// under its key.
    Delivered,
    /// `409`, the run closed under the call — the run's last look
    /// found the program's queue empty — or a `5xx`, a server that
    /// could not be reached, an answer that was not `204`: the batches
    /// are the proxy's again, for the next `/run`.
    Returned,
    /// Another `4xx`: the agent's server refused the item — content it
    /// will not take — in its own words. Every batch's fate is the
    /// error, and none is sent again.
    Refused(Error),
}

/// Hand `item` to the run in flight, on a task of its own: `POST
/// /enqueue` with it, tagged by its `type` — the chat at the head of
/// the queue, joined, or the one decision there — which the program
/// answers once it has it, at once or held. The driver reads the
/// outcome when it arrives and never waits on it; the task's abort is
/// the call let go, when the run it was for ends first.
pub fn deliver(proxy: Arc<Proxy>, item: Item) -> (oneshot::Receiver<Outcome>, AbortHandle) {
    let (sender, receiver) = oneshot::channel();
    let call = tokio::spawn(async move {
        let request: &agent::enqueue::request::Request = &item;
        let Ok(body) = serde_json::to_vec(request) else {
            let _ = sender.send(Outcome::Returned);
            return;
        };
        let response = proxy
            .upstream
            .http()
            .post(proxy.upstream.url("/enqueue"))
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await;
        let outcome = match response {
            Ok(response) if response.status() == StatusCode::NO_CONTENT => Outcome::Delivered,
            Ok(response) if response.status() == StatusCode::CONFLICT => Outcome::Returned,
            Ok(response) if response.status().is_client_error() => Outcome::Refused(status_error(response).await),
            Ok(_) | Err(_) => Outcome::Returned,
        };
        let _ = sender.send(outcome);
    });
    (receiver, call.abort_handle())
}
