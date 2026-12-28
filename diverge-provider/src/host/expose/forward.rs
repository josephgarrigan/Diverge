//! One request, carried to its exposure's connector and its response
//! carried back, for as long as the exposure lasts.

use std::io;
use std::pin::pin;
use std::sync::Arc;

use axum::body::{Body, BodyDataStream};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::Response;
use bytes::Bytes;
use diverge_sdk::CHUNK_SIZE;
use diverge_sdk::provider::endpoints::expose::run::server::channel_request as announce;
use diverge_sdk::shared::containers::frontend::input::Input;
use diverge_sdk::shared::containers::frontend::output::{self, Owned};
use diverge_sdk::shared::containers::frontend::request::Head;
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::server::answer::{Answer, answer};
use diverge_sdk::wire::server::channel::Channel;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::StreamExt as _;
use hyper::upgrade::{OnUpgrade, Upgraded};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, ReadHalf, WriteHalf};
use tokio::sync::{mpsc, oneshot, watch};

use super::listen::status;
use crate::protocol::endpoints::containers::run::encoded::encoded;
use crate::protocol::exposures::{Connector, Exposure};

/// The caller's side of one request, past its head: the body it
/// sends, the connection it would switch protocols on, and where its
/// response is handed back.
pub(super) struct Caller {
    /// The request's body, piece by piece.
    pub body: BodyDataStream,
    /// The connection after a switch of protocols, for a request that
    /// asked for one.
    pub upgrade: Option<OnUpgrade>,
    /// Where the response goes. Dropped unsent, the caller is answered
    /// `502`.
    pub respond: oneshot::Sender<Response>,
}

/// The caller's connection after a switch, its read half and its
/// write half.
type Reading = ReadHalf<TokioIo<Upgraded>>;
type Writing = WriteHalf<TokioIo<Upgraded>>;

/// How large a piece is read off a switched connection at a time: at
/// most one frame, [`CHUNK_SIZE`].
const READ: usize = CHUNK_SIZE;

/// Carry one request to `exposure`'s connector, and its response back,
/// until the response is whole, the caller is gone, or the exposure
/// ends.
///
/// The rules:
///
/// 1. **The exposure's end ends it.** Every wait here is raced against
///    the exposure's end. At the end the request is dropped where it
///    stands: what was open on the scope is let go of, and the
///    caller is answered as the protocol states of a request not
///    served — `502`, with an empty body, where no head was sent; the
///    connection closed, a switched one included, where one was.
/// 2. **A pair of channels.** The request is a pair of channels on
///    the exposure's scope: one this end opens, carrying the id and
///    the head, which the connector answers with the response; one
///    the connector opens quoting the id, which this end answers with
///    the body and finishes.
/// 3. **No cancel to the connector.** A request that ends before the
///    connector finished its answer — the caller gone, the response
///    broken — has the connector's half finished, with no `End` where
///    the body was not whole, and the answer still coming taken and
///    discarded, to its finish or the exposure's end.
pub(super) async fn forward(exposure: Arc<Exposure>, head: Head, caller: Caller) {
    let mut ended = exposure.ended();
    connector_(&exposure.connector, head, caller, &mut ended).await;
}

/// Rules 2 and 3: the request as a pair of channels on the connector's
/// scope.
async fn connector_(connector: &Connector, head: Head, caller: Caller, ended: &mut watch::Receiver<bool>) {
    let (request_id, waiting) = connector.open().await;
    let Some(payload) = encoded(&announce::Frame { request_id, head }) else {
        connector.forget(request_id).await;
        return;
    };
    let theirs = tokio::select! {
        theirs = connector.scope.send_channel_request(&payload) => theirs,
        // Rule 1.
        () = over(ended) => {
            connector.forget(request_id).await;
            return;
        }
    };
    let mut feed = Feed {
        scope: Arc::clone(&connector.scope),
        waiting: Some(waiting),
        half: None,
    };
    let mut answers = Answers(theirs);
    let finished = relay(&mut feed, &mut answers, caller, ended).await;
    // The connector's half: finished where it opened, and where it
    // did not, the id forgotten — under the lock a delivery takes, so
    // that a half delivered before the forgetting is in the receiver
    // by now, and is finished too.
    let Feed { scope, waiting, half } = feed;
    let half = match half {
        Some(half) => Some(half),
        None => {
            connector.forget(request_id).await;
            waiting.and_then(|mut waiting| waiting.try_recv().ok())
        }
    };
    if let Some(half) = half {
        scope.send_channel_response_finish(half).await;
    }
    // Rule 3.
    if !finished {
        tokio::select! {
            () = answers.0.discard() => {}
            () = over(ended) => {}
        }
    }
}

/// Feed the caller's body to the connector and relay the connector's answer
/// to the caller, each as a future of its own so that neither waits on
/// the other, until the answer is over, the caller is gone or the
/// exposure ends. `true` when the connector's answer was read to its
/// finish.
async fn relay(feed: &mut Feed, answers: &mut Answers, caller: Caller, ended: &mut watch::Receiver<bool>) -> bool {
    let Caller { body, upgrade, respond } = caller;
    let (switch, switched) = oneshot::channel();
    let feeding = feeding(feed, body, upgrade.is_some().then_some(switched));
    let answering = answering(answers, respond, upgrade, switch);
    let mut feeding = pin!(feeding);
    let mut answering = pin!(answering);
    let mut fed = false;
    loop {
        tokio::select! {
            finished = &mut answering => return finished,
            gone = &mut feeding, if !fed => {
                if gone {
                    return false;
                }
                fed = true;
            }
            // Rule 1 of `forward`.
            () = over(ended) => return false,
        }
    }
}

/// The caller's body, to the connector. `true` when the caller is gone:
/// its body broke, or its switched connection did.
///
/// In order:
///
/// 1. Every piece of the request's body, each as `Body` frames of at
///    most [`CHUNK_SIZE`].
/// 2. For a request that asked to switch protocols, the answer's head
///    is waited for: on a switch, every piece the caller then sends on
///    the connection, until it closes its side.
/// 3. `End`.
///
/// A connector that takes no more ends the feeding where it stands, with
/// no `End`: the answer's own end is what follows.
async fn feeding(feed: &mut Feed, mut body: BodyDataStream, switched: Option<oneshot::Receiver<Option<Reading>>>) -> bool {
    // Step 1.
    while let Some(piece) = body.next().await {
        let Ok(piece) = piece else {
            return true;
        };
        for chunk in piece.chunks(CHUNK_SIZE) {
            if !feed.body(chunk).await {
                return false;
            }
        }
    }
    // Step 2.
    if let Some(switched) = switched
        && let Ok(Some(mut reading)) = switched.await
    {
        let mut buffer = vec![0u8; READ];
        loop {
            match reading.read(&mut buffer).await {
                Ok(0) => break,
                Ok(read) => {
                    if !feed.body(&buffer[..read]).await {
                        return false;
                    }
                }
                Err(_) => return true,
            }
        }
    }
    // Step 3.
    feed.end().await;
    false
}

/// The connector's answer, to the caller. `true` when the answer was read
/// to its finish; `false` when it stopped before that — the caller
/// gone, or the answer not one a response is made of.
///
/// The rules:
///
/// 1. The first frame is the `Head`: the response's status and
///    headers. A `101` to a request that asked to switch protocols
///    switches the connection, and every `Body` after it is written to
///    the caller as it is; any other head begins a response whose body
///    every `Body` after it is a piece of.
/// 2. The finish after a head is the response whole: its body ended,
///    or the switched connection's write side closed.
/// 3. An answer with no head — a finish first, an `Error` first, a
///    `Body` first, a frame that does not decode first, a head whose
///    status is none — is no response: `502`, with an empty body. An
///    `Error`'s content goes nowhere.
/// 4. An `Error`, a second `Head`, a frame that does not decode, or a
///    stream that breaks, after the head, is the response broken off:
///    the caller's connection is closed, and no status follows.
/// 5. The caller gone — its response no longer wanted — ends it.
async fn answering(answers: &mut Answers, respond: oneshot::Sender<Response>, mut upgrade: Option<OnUpgrade>, switch: oneshot::Sender<Option<Reading>>) -> bool {
    let mut respond = Some(respond);
    let mut switch = Some(switch);
    let mut out = Out::Unanswered;
    loop {
        let item = match (&mut out, &mut respond) {
            (Out::Body(pieces), _) => tokio::select! {
                item = answers.next() => item,
                // Rule 5.
                () = pieces.closed() => return false,
            },
            (Out::Unanswered, Some(respond)) => tokio::select! {
                item = answers.next() => item,
                // Rule 5.
                () = respond.closed() => return false,
            },
            _ => answers.next().await,
        };
        match item {
            // Rule 1.
            Some(Ok(Owned::Head(head))) => {
                let Some(respond) = respond.take() else {
                    // Rule 4.
                    out.broken().await;
                    return false;
                };
                let switching = if head.status == StatusCode::SWITCHING_PROTOCOLS.as_u16() { upgrade.take() } else { None };
                match switching {
                    Some(upgrade) => {
                        let Some(response) = response(&head, Body::empty()) else {
                            let _ = respond.send(status(StatusCode::BAD_GATEWAY));
                            return false;
                        };
                        if respond.send(response).is_err() {
                            return false;
                        }
                        let Ok(upgraded) = upgrade.await else {
                            return false;
                        };
                        let (reading, writing) = tokio::io::split(TokioIo::new(upgraded));
                        if let Some(switch) = switch.take() {
                            let _ = switch.send(Some(reading));
                        }
                        out = Out::Switched(writing);
                    }
                    None => {
                        let (pieces, taken) = mpsc::channel(1);
                        let Some(response) = response(&head, Body::from_stream(body(taken))) else {
                            let _ = respond.send(status(StatusCode::BAD_GATEWAY));
                            return false;
                        };
                        if respond.send(response).is_err() {
                            return false;
                        }
                        if let Some(switch) = switch.take() {
                            let _ = switch.send(None);
                        }
                        out = Out::Body(pieces);
                    }
                }
            }
            Some(Ok(Owned::Body(bytes))) => match &mut out {
                // Rule 3.
                Out::Unanswered => {
                    if let Some(respond) = respond.take() {
                        let _ = respond.send(status(StatusCode::BAD_GATEWAY));
                    }
                    return false;
                }
                Out::Body(pieces) => {
                    if pieces.send(Piece::Body(bytes)).await.is_err() {
                        return false;
                    }
                }
                Out::Switched(writing) => {
                    if writing.write_all(&bytes).await.is_err() {
                        return false;
                    }
                }
            },
            // Rules 3 and 4.
            Some(Ok(Owned::Error(_))) | Some(Err(())) => {
                if let Some(respond) = respond.take() {
                    let _ = respond.send(status(StatusCode::BAD_GATEWAY));
                }
                out.broken().await;
                return false;
            }
            None => {
                match out {
                    // Rule 3.
                    Out::Unanswered => {
                        if let Some(respond) = respond.take() {
                            let _ = respond.send(status(StatusCode::BAD_GATEWAY));
                        }
                    }
                    // Rule 2.
                    Out::Body(pieces) => {
                        let _ = pieces.send(Piece::Whole).await;
                    }
                    Out::Switched(mut writing) => {
                        let _ = writing.shutdown().await;
                    }
                }
                return true;
            }
        }
    }
}

/// Where the answer's frames after the head go.
enum Out {
    /// No head yet.
    Unanswered,
    /// A response's body.
    Body(mpsc::Sender<Piece>),
    /// A switched connection's write half.
    Switched(Writing),
}

impl Out {
    /// The response broken off after its head: a body ended with an
    /// error, which closes the caller's connection, and a switched
    /// connection closed by its drop.
    async fn broken(&mut self) {
        if let Out::Body(pieces) = self {
            let _ = pieces.send(Piece::Broken).await;
        }
    }
}

/// One thing a response's body is told.
enum Piece {
    /// A piece of it.
    Body(Bytes),
    /// It is whole.
    Whole,
    /// It broke off.
    Broken,
}

/// A response's body, from the pieces it is told. The rules:
///
/// 1. Every `Body` is a piece of it, as it came.
/// 2. `Whole` ends it.
/// 3. `Broken`, and the sender gone with neither said — the request
///    dropped at its exposure's end — end it with an error, which
///    closes the caller's connection: a body cut short is never one a
///    caller takes for whole.
fn body(taken: mpsc::Receiver<Piece>) -> impl futures_util::Stream<Item = Result<Bytes, io::Error>> {
    futures_util::stream::unfold(Some(taken), |taken| async move {
        let mut taken = taken?;
        match taken.recv().await {
            // Rule 1.
            Some(Piece::Body(bytes)) => Some((Ok(bytes), Some(taken))),
            // Rule 2.
            Some(Piece::Whole) => None,
            // Rule 3.
            Some(Piece::Broken) | None => Some((Err(io::Error::other("the response was broken off")), None)),
        }
    })
}

/// The response `head` states, with `body`: `None` for a status that
/// is none. A header that is not one is left out.
fn response(head: &output::Head, body: Body) -> Option<Response> {
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::from_u16(head.status).ok()?;
    for (name, value) in &head.headers {
        if let (Ok(name), Ok(value)) = (HeaderName::from_bytes(name.as_bytes()), HeaderValue::from_str(value)) {
            response.headers_mut().append(name, value);
        }
    }
    Some(response)
}

/// Where a request's body goes: onto the connector's half, once the
/// connector has opened it.
struct Feed {
    /// The exposure's scope.
    scope: Arc<ScopeHandle>,
    /// The half's channel number, still to come.
    waiting: Option<oneshot::Receiver<u32>>,
    /// The half's channel number, come.
    half: Option<u32>,
}

impl Feed {
    /// One piece of the body. `false` when the connector takes no
    /// more.
    async fn body(&mut self, bytes: &[u8]) -> bool {
        self.send(&Input::Body(bytes)).await
    }

    /// The body's end.
    async fn end(&mut self) {
        self.send(&Input::End).await;
    }

    /// One frame on the connector's half, waiting for the half first:
    /// a connector that opens none is one this waits on until the
    /// request ends. `false` when the half will never open.
    async fn send(&mut self, frame: &Input<'_>) -> bool {
        if self.half.is_none() {
            // Awaited where it stands, never moved out: a wait dropped
            // part way leaves the receiver here, for the end to read.
            let Some(receiver) = self.waiting.as_mut() else {
                return false;
            };
            match receiver.await {
                Ok(channel) => self.half = Some(channel),
                Err(_) => {
                    self.waiting = None;
                    return false;
                }
            }
            self.waiting = None;
        }
        let (Some(half), Some(payload)) = (self.half, encoded(frame)) else {
            return false;
        };
        self.scope.send_channel_response(half, &payload).await;
        true
    }
}

/// Where a request's answer comes from: the channel this end opened
/// on the connector's scope.
struct Answers(Channel);

impl Answers {
    /// The next frame of the answer: `None` at its finish, an error
    /// for a stream that broke or a frame that is none.
    async fn next(&mut self) -> Option<Result<Owned, ()>> {
        loop {
            let Some(bytes) = self.0.response_receiver.recv().await else {
                // The scope over, or the connection: no finish.
                return Some(Err(()));
            };
            match answer(&bytes) {
                Some(Answer::Frame(payload)) => {
                    return Some(output::Frame::decode(&payload).map(|frame| frame.owned(&payload)).map_err(|_| ()));
                }
                Some(Answer::Finish) => return None,
                None => {}
            }
        }
    }
}

/// Resolves once the exposure has ended. A sender gone is the end too.
async fn over(ended: &mut watch::Receiver<bool>) {
    let _ = ended.wait_for(|ended| *ended).await;
}
