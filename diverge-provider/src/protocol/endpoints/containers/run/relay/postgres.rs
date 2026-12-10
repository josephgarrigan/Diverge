//! A database connection the container opened: a pair on each wire.

use std::sync::Arc;

use super::super::encoded::encoded;
use super::super::family::Runs;
use super::super::own::Own;
use super::super::run::Run;
use diverge_sdk::shared::containers::postgres;
use diverge_sdk::wire::server::answer::{Answer, answer};

/// The proxy announced a connection under its id, for the scope
/// the driver dialled, and holds the driver's bytes. This end mints an
/// id for the caller, remembers the proxy's under it, and opens the
/// provider's half on the run scope, carrying the same scope:
/// everything the database says comes back on it and goes onto the
/// proxy's channel, until the caller finishes — or declines with the
/// empty finish. The caller's own half, quoting this end's id, is
/// what opens this end's half on the begin scope, in `serve`.
pub(crate) async fn postgres<R: Runs>(run: Arc<Run>, channel: u32, request: postgres::request::Connect) {
    let caller_id = run.pairs.open(request.connection_id).await;
    let Some(payload) = encoded(&R::Ask::from(Own::Postgres(caller_id, request.scope))) else {
        run.pairs.forget(caller_id).await;
        let _ = run.begin.finish(channel).await;
        return;
    };
    let mut half = run.scope.send_channel_request(&payload).await;
    let mut finished = true;
    while let Some(bytes) = half.response_receiver.recv().await {
        match answer(&bytes) {
            Some(Answer::Frame(payload)) => {
                if run.begin.respond(channel, &payload).await.is_err() {
                    finished = false;
                    break;
                }
            }
            Some(Answer::Finish) => break,
            None => {}
        }
    }
    let _ = run.begin.finish(channel).await;
    run.pairs.forget(caller_id).await;
    // The proxy's channel went first — the program's socket closed —
    // with the caller's half still open. This end sends the caller no
    // cancel: it takes what the database still says and keeps none of
    // it (see [`Channel::discard`](diverge_sdk::wire::server::channel::Channel::discard)),
    // and the caller ends its half at the finish of the other, which
    // the proxy's finish already was.
    if !finished {
        half.discard().await;
    }
}
