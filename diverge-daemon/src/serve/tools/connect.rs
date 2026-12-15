//! Serving a tool to a client or another daemon: its container up
//! and held, and its MCP exchanges answered on the scope's channels.

use std::sync::Arc;

use diverge_sdk::daemon::creator::Creator;
use diverge_sdk::daemon::endpoints::tools::connect::client::channel_request;
use diverge_sdk::daemon::endpoints::tools::connect::client::request;
use diverge_sdk::daemon::endpoints::tools::connect::server::response::Frame;
use diverge_sdk::daemon::grant::tools::Over;
use diverge_sdk::daemon::tool_log::{self as log, Item};
use diverge_sdk::shared::mcp::attestation::Caller;
use diverge_sdk::shared::mcp::{self, attest_request};
use diverge_sdk::wire::decode::Decode as _;
use diverge_sdk::wire::encode::{Encode, Writer};
use diverge_sdk::wire::frame::client::ClientFrame;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use futures_util::StreamExt as _;
use rmcp::model::{ErrorData, GetMeta as _};
use tokio::task::JoinSet;

use super::{reaches, resolve};
use crate::containers::lifecycle::{Answer, Ask, End};
use crate::containers::{self, AskError, ToolRun, tool_log};
use crate::daemon::Daemon;
use crate::judge::{self, Standing, Who};
use crate::serve::{files, reply};
use crate::store;

/// Answer the connect, serve its channels until the client disconnects
/// or the tool's run ends, then finish the scope.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, who: Who, daemon: &Arc<Daemon>) {
    let scope = Arc::new(scope);
    if let Err(error) = serve(&scope, frame, who, daemon).await {
        reply::reply(&scope, &Frame::Error(reply::failure(&error))).await;
    }
    scope.send_response_finish().await;
}

/// `Forbidden` with no `connect` grant at all; `NotFound`; `Forbidden`
/// for a tool the grants do not reach — another daemon's tool is never
/// found, so none is ever served onward from here: one further away is
/// reached by the route its listing names, the connect relayed to the
/// daemon that runs it; the scope counted on the tool, as the rules
/// below state;
/// the container started, or
/// touched if it runs, as a user
/// of the scope's own, which failing is the `Error`; else exactly one
/// `Connected`, telling the tool's image and template for the other
/// daemon to attest with, and then the scope held until the run ends
/// or the client disconnects: every channel the client opens is one
/// of the five MCP exchanges, put to the tool stamped with the caller
/// as this daemon authorized the connection — an account by the identity its
/// handshake established, an agent's container or a tool's by what
/// its run attests, and nothing the client said of itself, in
/// place of
/// anything the client stamped — and answered by the tool's
/// server on a task of its own, each answer attested as this daemon's
/// own tool,
/// in place of anything the tool's server put; or the disconnect; a
/// channel request that does not decode is finished with nothing. On
/// either end the tasks are ended and the scope lets the tool go.
///
/// The rules of the scope's count on the tool:
///
/// 1. **A connect makes no tool.** The tool is one an agent declares
///    or lists, or one another connect keeps: a template with no tool
///    under the owner named is `NotFound`.
/// 2. **Counted before it is started.** The scope is counted on the
///    tool under its template's lock, with the tool's row read again
///    there: from then the tool is had, by this scope, and a removal
///    of the last agent that has it leaves the tool. A tool removed
///    before the lock was taken is `NotFound`, and nothing is started.
/// 3. **Counted out at the scope's end, and the tool looked at.** The
///    count is let go when the scope ends, however it ends, and the
///    tool is removed then if nothing has it any more: see
///    [`reap`](containers::reap).
/// 4. **Its owner's delete ends it.** A tool an agent owns goes with
///    that agent's delete whatever is counted on it: its run is
///    stopped, which ends the scope.
async fn serve(scope: &Arc<ScopeHandle>, frame: request::Frame, who: Who, daemon: &Arc<Daemon>) -> Result<(), store::Error> {
    let mut conn = daemon.store.acquire().await?;
    let Some(standing) = Standing::of(&mut conn, who.clone()).await? else {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    };
    if !judge::tools::holds(&standing, Over::Connect) {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    let sender = Arc::new(standing.creator.clone());
    // Rule 1.
    let Some((tool, _)) = resolve(&mut conn, daemon, &frame.tool, false).await? else {
        reply::reply(scope, &Frame::NotFound).await;
        return Ok(());
    };
    let reached = reaches(&mut conn, daemon, &standing, Over::Connect, &tool).await?;
    drop(conn);
    if !reached {
        reply::reply(scope, &Frame::Forbidden).await;
        return Ok(());
    }
    scope.allowed().await;
    // Whoever asks is attested as what it is — an account, an agent's
    // container or a tool's: see [`files::caller`]. A client's and a
    // tool's carry a scope id minted fresh, so one connect scope is
    // one MCP session in the tool; an agent's is the agent's own
    // caller, and so its own session with the tool.
    let caller = match files::caller(daemon, &who, &standing).await {
        Ok(caller) => Arc::new(caller),
        Err(error) => {
            reply::reply(scope, &Frame::Error(reply::failure(&error))).await;
            return Ok(());
        }
    };
    let template = tool.template.clone();
    // Rule 2.
    let counted = {
        let mut tx = daemon.store.begin().await?;
        store::tools::lock(&mut tx, &template).await?;
        if store::tools::by_id(&mut tx, tool.id, false).await?.is_none() {
            reply::reply(scope, &Frame::NotFound).await;
            return Ok(());
        }
        let counted = daemon.live.connect_tool(tool.id).await;
        tx.commit().await?;
        counted
    };
    let connection = daemon.live.mint_connection().await;
    let run = match containers::use_tool(daemon, tool.id, diverge_sdk::daemon::lifecycle::Cause::Connect).await {
        Ok(run) => run,
        Err(error) => {
            // Rule 3.
            drop(counted);
            containers::reap_now(daemon, std::slice::from_ref(&template)).await;
            let error = match (error.unsupported(), error.no_source()) {
                (Some(what), _) => reply::unsupported(what),
                (None, Some(what)) => reply::no_source(what),
                (None, None) => reply::failure(&error),
            };
            reply::reply(scope, &Frame::Error(error)).await;
            return Ok(());
        }
    };
    let scoped = Scoped {
        daemon: Arc::clone(daemon),
        run: Arc::clone(&run),
        caller: Arc::clone(&caller),
        template: template.clone(),
        held: Some((containers::connect(&run, connection).await, counted)),
    };
    reply::reply(
        scope,
        &Frame::Connected {
            image: run.attestation.image().clone(),
            template,
            name: run.name.clone(),
        },
    )
    .await;
    let mut tasks = JoinSet::new();
    let mut ended = run.ended.subscribe();
    loop {
        tokio::select! {
            request = scope.recv_channel_request() => {
                let Some(bytes) = request else {
                    break;
                };
                let Ok(ClientFrame::ChannelRequest { channel, payload, .. }) = ClientFrame::decode(&bytes) else {
                    continue;
                };
                match channel_request::Frame::decode(payload) {
                    Ok(channel_request::Frame::Disconnect) => break,
                    Ok(ask) => {
                        tasks.spawn(answer(Arc::clone(daemon), Arc::clone(scope), Arc::clone(&run), Arc::clone(&caller), Arc::clone(&sender), channel, ask));
                    }
                    Err(_) => scope.send_channel_response_finish(channel).await,
                }
            }
            // Every answered exchange reaped as it ends, so the set
            // holds only those in flight.
            Some(_) = tasks.join_next(), if !tasks.is_empty() => {}
            () = over(&mut ended) => break,
        }
    }
    // Every exchange ended, and waited for, before the session goes:
    // none is left to use it again after.
    tasks.abort_all();
    while tasks.join_next().await.is_some() {}
    scoped.close().await;
    Ok(())
}

/// What one connect scope holds in the tool from its `Connected` on:
/// its hold on the run, its count on the tool, and its MCP session —
/// the one its fresh caller names. Let go once, as the scope ends:
/// [`close`](Scoped::close) on the way out, or the drop however else
/// it ends.
struct Scoped {
    /// The daemon.
    daemon: Arc<Daemon>,
    /// The run.
    run: Arc<ToolRun>,
    /// The scope's caller: its session's name.
    caller: Arc<Caller>,
    /// The tool's template, by id: what its removal is looked for
    /// under once the count is let go.
    template: String,
    /// The hold on the run and the count on the tool, until they are
    /// let go.
    held: Option<(containers::Hold, containers::Guard)>,
}

impl Scoped {
    /// The scope is over: [`closed`] in a task of its own, waited for,
    /// so a caller cancelled meanwhile tears nothing.
    async fn close(mut self) {
        if let Some((hold, counted)) = self.held.take() {
            let _ = tokio::spawn(closed(Arc::clone(&self.daemon), Arc::clone(&self.run), Arc::clone(&self.caller), self.template.clone(), hold, counted)).await;
        }
    }
}

impl Drop for Scoped {
    fn drop(&mut self) {
        let Some((hold, counted)) = self.held.take() else {
            return;
        };
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(closed(Arc::clone(&self.daemon), Arc::clone(&self.run), Arc::clone(&self.caller), self.template.clone(), hold, counted));
        }
    }
}

/// The connect scope's end in the tool, the one place it is: its MCP
/// session closed in the tool, on a task of its own that the teardown
/// does not wait for
/// ([`close_session`](tool_log::close_session)); its session forgotten
/// on the run — its key out of the run's sessions, its notifications
/// reader ended — its hold on the run let go; and then its count on
/// the tool, after which the tool is removed if nothing has it any
/// more: rule 3 of [`serve`]. The close is sent
/// whether or not the key was there, since a close of a session not
/// open is answered `Closed` all the same. An agent's session is not
/// the scope's: it is the one the agent's own calls into the tool
/// ride, which ends with the agent and not with a connect of its, so
/// a scope an agent's container opened closes no session and lets
/// only its hold and its count go.
async fn closed(daemon: Arc<Daemon>, run: Arc<ToolRun>, caller: Arc<Caller>, template: String, hold: containers::Hold, counted: containers::Guard) {
    if !matches!(*caller, Caller::Agent(_)) {
        tool_log::close_session(&run, &caller);
        tool_log::end_session(&run, &caller).await;
    }
    hold.disconnect().await;
    drop(counted);
    containers::reap_now(&daemon, std::slice::from_ref(&template)).await;
}

/// Resolves when the run has ended, or its word is gone.
async fn over(ended: &mut tokio::sync::watch::Receiver<bool>) {
    while !*ended.borrow_and_update() {
        if ended.changed().await.is_err() {
            return;
        }
    }
}

/// One channel, answered: the exchange put to the tool
/// stamped with `caller`, this daemon's word on who is asking, its
/// answer attested as this daemon's own tool, sent as one channel
/// response and the finish — or, for the notifications, which carry
/// no request, one per notification until the
/// tool's stream ends. A disconnect never reaches here. Every
/// exchange is a use of the tool, in flight into it from before it
/// is sent until it is answered. A call and a read
/// are on the graph, each one event from `sender` — the account
/// the connect is served for, as a client — to the tool, however the
/// tool answers; a listing is not.
async fn answer(daemon: Arc<Daemon>, scope: Arc<ScopeHandle>, run: Arc<ToolRun>, caller: Arc<Caller>, sender: Arc<Creator>, channel: u32, ask: channel_request::Frame) {
    run.touch();
    containers::tool_log::session(&daemon, &run, &caller).await;
    let _flying = run.inflight.enter();
    match ask {
        // Neither reaches here: the wire acts on both where they
        // arrive.
        channel_request::Frame::Disconnect | channel_request::Frame::McpNotificationsCancel(_) => {}
        channel_request::Frame::McpListTools(request) => {
            let mut params = request.0.unwrap_or_default();
            attest_request(&mut params, &*caller);
            let frame = match run.handle.list_tools(&caller, Some(params)).await {
                Ok(mut result) => {
                    for tool in &mut result.tools {
                        run.attest(tool.meta.get_or_insert_default());
                    }
                    mcp::list_tools::response::Frame::Result(result)
                }
                Err(error) => mcp::list_tools::response::Frame::Error(ErrorData::internal_error(error.to_string(), None)),
            };
            respond(&scope, channel, &frame).await;
        }
        channel_request::Frame::McpListResources(request) => {
            let mut params = request.0.unwrap_or_default();
            attest_request(&mut params, &*caller);
            let frame = match run.handle.list_resources(&caller, Some(params)).await {
                Ok(mut result) => {
                    for resource in &mut result.resources {
                        run.attest(resource.meta.get_or_insert_default());
                    }
                    mcp::list_resources::response::Frame::Result(result)
                }
                Err(error) => mcp::list_resources::response::Frame::Error(ErrorData::internal_error(error.to_string(), None)),
            };
            respond(&scope, channel, &frame).await;
        }
        channel_request::Frame::McpCallTool(request) => {
            // The ask, from its keeping to its answer's, in a task of
            // its own: a scope that ends meanwhile aborts this one, and
            // leaves no ask open on the tool's log.
            let (daemon, run) = (Arc::clone(&daemon), Arc::clone(&run));
            let frame = tokio::spawn(async move {
                let call = log::Call { caller: (*caller).clone(), name: request.0.name.to_string(), arguments: request.0.arguments.clone() };
                let ask = tool_log::begin(&daemon, &run, Item::Call(call), Ask::Call).await;
                let mut params = request.0;
                attest_request(&mut params, &*caller);
                containers::events::record(&daemon, &sender, &run.sender).await;
                let answered = match run.handle.call_tool(&caller, params).await {
                    Ok(mut result) => {
                        run.attest(result.meta.get_or_insert_default());
                        Ok(result)
                    }
                    Err(error) => Err(error),
                };
                tool_log::end(&daemon, &run, ask, |call| match &answered {
                    Ok(result) => Answer::Kept(Item::CallResult(log::CallResult { call, result: result.clone() })),
                    Err(AskError::Interrupted) => Answer::Interrupted,
                    Err(error) => Answer::Kept(Item::CallError(log::CallError { call, error: tool_log::words(&error.to_string()) })),
                })
                .await;
                match answered {
                    Ok(result) => mcp::call_tool::response::Frame::Result(result),
                    Err(error) => mcp::call_tool::response::Frame::Error(interrupted(error, &run).await),
                }
            })
            .await;
            if let Ok(frame) = frame {
                respond(&scope, channel, &frame).await;
            }
        }
        channel_request::Frame::McpReadResource(request) => {
            let (daemon, run) = (Arc::clone(&daemon), Arc::clone(&run));
            let frame = tokio::spawn(async move {
                let read = log::Read { caller: (*caller).clone(), uri: request.0.uri.clone() };
                let ask = tool_log::begin(&daemon, &run, Item::Read(read), Ask::Read).await;
                let mut params = request.0;
                attest_request(&mut params, &*caller);
                containers::events::record(&daemon, &sender, &run.sender).await;
                let answered = match run.handle.read_resource(&caller, params).await {
                    Ok(mut result) => {
                        run.attest(result.meta.get_or_insert_default());
                        Ok(result)
                    }
                    Err(error) => Err(error),
                };
                tool_log::end(&daemon, &run, ask, |read| match &answered {
                    Ok(result) => Answer::Kept(Item::ReadResult(log::ReadResult { read, result: result.clone() })),
                    Err(AskError::Interrupted) => Answer::Interrupted,
                    Err(error) => Answer::Kept(Item::ReadError(log::ReadError { read, error: tool_log::words(&error.to_string()) })),
                })
                .await;
                match answered {
                    Ok(result) => mcp::read_resource::response::Frame::Result(result),
                    Err(error) => mcp::read_resource::response::Frame::Error(interrupted(error, &run).await),
                }
            })
            .await;
            if let Ok(frame) = frame {
                respond(&scope, channel, &frame).await;
            }
        }
        channel_request::Frame::McpNotifications(_) => {
            match run.handle.notifications(&caller).await {
                // The client's cancel of the channel, or the scope
                // over, lets the stream go, which cancels it in the
                // tool.
                Ok(mut stream) => loop {
                    let item = tokio::select! {
                        item = stream.next() => item,
                        () = scope.cancelled(channel) => break,
                    };
                    let Some(item) = item else {
                        break;
                    };
                    {
                        let frame = match item {
                            Ok(mut notification) => {
                                run.attest(notification.get_meta_mut());
                                mcp::notifications::response::Frame::Notification(notification)
                            }
                            Err(error) => mcp::notifications::response::Frame::Error(ErrorData::internal_error(format!("{error:?}"), None)),
                        };
                        let last = matches!(frame, mcp::notifications::response::Frame::Error(_));
                        send(&scope, channel, &frame).await;
                        if last {
                            break;
                        }
                    }
                }
                Err(error) => {
                    send(&scope, channel, &mcp::notifications::response::Frame::Error(ErrorData::internal_error(error, None))).await;
                }
            }
            scope.send_channel_response_finish(channel).await;
        }
    }
}

/// The MCP error the caller of a call or a read that got no answer of
/// the tool's is answered with: an interrupted ask says so, with the
/// run's reason when it is known.
async fn interrupted(error: AskError, run: &ToolRun) -> ErrorData {
    error.to_error_data(run.ending.lock().await.and_then(End::reason))
}

/// One channel response, then the finish: a unary exchange's answer.
async fn respond<F: Encode>(scope: &ScopeHandle, channel: u32, frame: &F) {
    send(scope, channel, frame).await;
    scope.send_channel_response_finish(channel).await;
}

/// One channel response. A frame that will not encode is the one
/// failure with nowhere to go, and is not sent; the finish that every
/// answer ends with is what the client then reads.
async fn send<F: Encode>(scope: &ScopeHandle, channel: u32, frame: &F) {
    let mut bytes = Vec::new();
    if frame.encode(&mut Writer::new(&mut bytes)).is_ok() {
        scope.send_channel_response(channel, &bytes).await;
    }
}
