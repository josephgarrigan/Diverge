//! One request through one of a tool program's two doors — its
//! frontend or its API: a scope of that door on the proxy, its body
//! asked of the caller as a write's content is, its answer relayed.
//! The two are one exchange opened by two tags, so one function
//! relays both, told which door it is.

use std::pin::pin;
use std::sync::Arc;

use futures_util::StreamExt as _;

use super::super::encoded::encoded;
use super::super::family::Family;
use super::super::render;
use super::super::run::Run;
use diverge_sdk::container_proxy::outside::endpoints::{api, frontend};
use diverge_sdk::shared::containers::frontend::output::Frame;
use diverge_sdk::shared::containers::frontend::request::Request;
use diverge_sdk::wire::server::answers::Answers;

/// Which of the program's two doors a request comes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Door {
    /// Its frontend: the proxy's `frontend` scope.
    Frontend,
    /// Its API: the proxy's `api` scope.
    Api,
}

/// Open the scope of `door` on the proxy with the request's head, feed
/// it the body the caller gives on the ask quoting the request's write
/// id, and put every frame of the answer on the caller's channel as it
/// comes, then the finish.
///
/// The rules:
///
/// 1. Every frame is relayed as it is: the form is the same at both
///    ends, and through both doors (see
///    [`frontend`](diverge_sdk::shared::containers::frontend) and
///    [`api`](diverge_sdk::shared::containers::api)).
/// 2. The body is asked for on a channel this end opens, quoting the
///    write id, as a write's content is: each piece goes to the proxy
///    as it comes, and the ask's finish is the body's end. A piece
///    that is the caller's error drops the request.
/// 3. A scope the proxy would not open, or a stream that breaks, is one
///    `Error` in this end's words, the proxy stopped.
/// 4. The proxy's connection ending is the container stopped: the
///    finish alone where nothing was answered, and one `Error` after a
///    head, since a finish after one states the answer whole.
/// 5. The caller's cancel of the channel, or its scope over, stops the
///    proxy's request.
/// 6. A body the proxy's request did not take to its end — the answer
///    ended first, or the request was stopped — is taken and discarded
///    to its finish (see [`Answers::discard`]): this end sends its
///    caller no cancel, and the caller ends the body at the answer's
///    finish.
pub(crate) async fn door<F: Family>(run: Arc<Run>, channel: u32, request: Request, door: Door) {
    let Some(ask) = F::write_ask(request.write_id) else {
        run.finish(channel).await;
        return;
    };
    let opened = match door {
        Door::Frontend => frontend::client::execute::execute(&run.proxy, request.head).await,
        Door::Api => api::client::execute::execute(&run.proxy, request.head).await,
    };
    match opened {
        Err(error) => run.respond(channel, encoded(&Frame::Error(render::proxy(error)))).await,
        Ok((mut stream, handle)) => {
            // Rule 2.
            let mut answers = Answers::open(&run.scope, &ask).await;
            {
                let mut body = (&mut answers).map(|item| match item {
                    Ok(payload) => F::content(&payload),
                    Err(_) => Err(render::content_stopped()),
                });
                let feeding = async {
                    while let Some(piece) = body.next().await {
                        match piece {
                            Ok(bytes) => {
                                if handle.body(&bytes).await.is_err() {
                                    return;
                                }
                            }
                            Err(_) => {
                                let _ = handle.cancel().await;
                                return;
                            }
                        }
                    }
                    let _ = handle.end().await;
                };
                // The answer out, as one future of its own, so that a
                // respond that waits for the caller to read holds neither
                // the body going in nor the watch for the caller gone: one
                // loop serving both stops for good once both are busy.
                // Whether the proxy's request is to be stopped at its end.
                let answering = async {
                    let mut begun = false;
                    while let Some(item) = stream.next().await {
                        match item {
                            // Rule 1.
                            Ok(frame) => {
                                begun = true;
                                run.respond(channel, encoded(&frame.as_frame())).await;
                            }
                            // Rule 4.
                            Err(frontend::client::execute::ExecuteStreamError::Closed) if !begun => return false,
                            // Rule 3.
                            Err(error) => {
                                run.respond(channel, encoded(&Frame::Error(render::proxy(error)))).await;
                                return true;
                            }
                        }
                    }
                    false
                };
                let mut answering = pin!(answering);
                let mut feeding = pin!(feeding);
                let mut fed = false;
                let stop = loop {
                    tokio::select! {
                        stop = &mut answering => break stop,
                        () = &mut feeding, if !fed => fed = true,
                        // Rule 5.
                        () = run.scope.cancelled(channel) => break true,
                    }
                };
                if stop {
                    let _ = handle.cancel().await;
                }
            }
            run.finish(channel).await;
            // Rule 6.
            answers.discard().await;
            return;
        }
    }
    run.finish(channel).await;
}
