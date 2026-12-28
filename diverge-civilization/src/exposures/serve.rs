//! One exposure held, and each request to it answered.

use std::convert::Infallible;
use std::sync::Arc;

use bytes::Bytes;
use diverge_sdk::civilization::expose::Door as Exposed;
use diverge_sdk::provider::endpoints::expose::run::client::execute::{Exposing, Incoming, Piece};
use diverge_sdk::shared::containers::frontend::output::{self, Owned};
use diverge_sdk::shared::containers::{api, frontend};
use diverge_sdk::shared::error::Error;
use diverge_sdk::shared::mcp::{self, attestation::Caller};
use futures_util::StreamExt as _;
use tokio::sync::{mpsc, watch};

use crate::containers::{Door, Opened, ToolKey};
use crate::civilization::{Civilization, Kind};
use crate::serve::files;
use crate::store::tools;

/// Hold one exposure: read every request the provider forwards on its
/// scope and answer each on a task of its own, until the exposure is
/// wanted no more or ends by itself. The rules:
///
/// 1. **Every request is read at once**, and answered beside the
///    others: a request that waits for its tool to start holds no
///    other back.
/// 2. **Stopped**, by the sync that wants it no more: the scope's
///    cancel is sent and the scope read to its finish, which is when
///    the provider has let the path go. The requests in flight are the
///    provider's to drop.
/// 3. **Ended by itself** — the provider's connection gone, or the
///    provider ending the scope: the hold says so to the exposures,
///    which show it closed, and the lists are told. A sync is asked
///    for, which opens it again where it may be opened: on the same
///    provider if it is still there, or, for an entry that names
///    none, on another.
pub(super) async fn hold(civilization: Arc<Civilization>, id: u64, tool: ToolKey, door: Exposed, mut exposing: Exposing, mut stop: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            incoming = exposing.next() => match incoming {
                // Rule 1.
                Some(incoming) => {
                    tokio::spawn(request(Arc::clone(&civilization), tool, door, incoming));
                }
                // Rule 3.
                None => {
                    civilization.exposures.ended(id, "the exposure ended: the provider's connection, or the provider, closed it").await;
                    civilization.live.changed(Kind::Tools);
                    // Held for as long as its tool has it: asked
                    // for again, at once, wherever it may be had.
                    super::sync_soon(&civilization);
                    return;
                }
            },
            // Rule 2. A sender gone is the stop too.
            () = async { let _ = stop.wait_for(|stop| *stop).await; } => {
                let _ = exposing.cancel().await;
                exposing.wait().await;
                return;
            }
        }
    }
}

/// Answer one request to an exposure of `tool` through `door`: a
/// frontend request or an API request of the tool's, put by the
/// public. The rules:
///
/// 1. **The path.** What follows the exposure's path goes beneath the
///    door's prefix, `/frontend` or `/api`. A path the door may not
///    reach, as [`beneath`](frontend::request::Head::beneath) states,
///    is answered `404`, this civilization's own response.
/// 2. **The door is declared, and the tool is up.** The image's
///    document must state the door, and the tool is started if it is
///    down, as [`open`] states. Where either fails the request is
///    declined, which the provider answers `502`.
/// 3. **The caller is the public.** Every header named
///    [`KEY`](mcp::KEY), in any case, is removed, and one is set to
///    [`Public`](Caller::Public) with a scope minted for this one
///    request.
/// 4. **Two directions, neither waiting on the other.** The answer's
///    frames go to the provider as they come; the request's body is
///    handed to the door piece by piece, one ahead. The body's `End`
///    ends the body and nothing else. The caller gone — the body's
///    finish with no `End` — ends the request; so does the answer's
///    end, and the exposure's.
/// 5. **A door that breaks is an error.** An answer that stops for a
///    failure is ended with an `Error`, so the provider closes the
///    caller's connection and takes no cut-off body for a whole one.
/// 6. **The tool is held for the whole of it**: the [`Opened`] is a
///    use of the container, which keeps it up, and is let go at the
///    end. A body the provider never asked for is taken back then.
async fn request(civilization: Arc<Civilization>, tool: ToolKey, door: Exposed, incoming: Incoming) {
    let (door, prefix) = match door {
        Exposed::Frontend => (Door::Frontend, frontend::request::PREFIX),
        Exposed::Api => (Door::Api, api::request::PREFIX),
    };
    // Rule 1.
    let mut head = incoming.head.clone();
    head.path = format!("{prefix}{}", head.path);
    if !head.beneath(prefix) {
        let answer = incoming.answer();
        let _ = answer.head(output::Head { status: 404, headers: Vec::new() }).await;
        let _ = answer.finish().await;
        return;
    }
    // Rule 2.
    let Some(opened) = open(&civilization, tool, door).await else {
        incoming.decline().await;
        return;
    };
    opened.touch();
    // Rule 3.
    head.headers.retain(|(name, _)| !name.eq_ignore_ascii_case(mcp::KEY));
    head.headers.push((mcp::KEY.to_string(), mcp::header(&Caller::Public { scope: uuid::Uuid::new_v4().to_string() })));
    let Ok((mut body, answer)) = incoming.take().await else {
        return;
    };
    let (pieces, taken) = mpsc::channel::<Bytes>(1);
    let stream = futures_util::stream::unfold(taken, |mut taken| async move { taken.recv().await.map(|piece| (Ok::<Bytes, Infallible>(piece), taken)) });
    let Ok((mut frames, write_id)) = opened.door(door, head, stream).await else {
        // No head sent: the finish is the request declined.
        let _ = answer.finish().await;
        return;
    };
    // Rule 4: the answer out.
    let out = async {
        while let Some(frame) = frames.next().await {
            let sent = match frame {
                Ok(Owned::Head(head)) => answer.head(head).await,
                Ok(Owned::Body(bytes)) => answer.body(&bytes).await,
                Ok(Owned::Error(error)) => {
                    let _ = answer.error(error).await;
                    return;
                }
                // Rule 5.
                Err(reason) => {
                    let _ = answer.error(Error(serde_json::json!({ "kind": "door", "error": reason }))).await;
                    return;
                }
            };
            if sent.is_err() {
                return;
            }
        }
    };
    // Rule 4: the body in.
    let inward = async {
        let mut pieces = Some(pieces);
        let mut whole = false;
        loop {
            match body.next().await {
                Some(Piece::Body(bytes)) => {
                    if let Some(sender) = &pieces
                        && sender.send(bytes).await.is_err()
                    {
                        pieces = None;
                    }
                }
                Some(Piece::End) => {
                    pieces = None;
                    whole = true;
                }
                // The body's finish: after its `End` it ends nothing,
                // and the answer goes on; with no `End` the caller is
                // gone.
                None if whole => std::future::pending::<()>().await,
                None => return,
            }
        }
    };
    tokio::select! {
        () = out => {}
        () = inward => {}
        () = answer.over() => {}
    }
    // Rule 6.
    opened.forget(write_id).await;
    let _ = answer.finish().await;
}

/// The tool's container, for a request through `door`: started if it
/// is down, and held for as long as the [`Opened`] lives, as a
/// frontend request or an API request of a client's opens it. `None`
/// where the request cannot be served: the tool, or its template, is
/// on record no more; its image's document does not state the door,
/// or could not be read; or the tool could not be started. Another
/// civilization's tool is no row this reads, and is never exposed here.
async fn open(civilization: &Arc<Civilization>, id: ToolKey, door: Door) -> Option<Opened> {
    let tool = {
        let mut conn = civilization.store.acquire().await.ok()?;
        tools::by_id(&mut conn, id, false).await.ok()??
    };
    if !matches!(files::declares(civilization, &tool.declared.image, door).await, Ok(Ok(true))) {
        return None;
    }
    files::open_tool(civilization, id, door.cause()).await.ok()
}
