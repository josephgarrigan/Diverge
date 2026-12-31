//! The five MCP exchanges over a run's served tools.
//!
//! Every exchange put to a served tool is in flight into the tool's
//! run from before it is sent to its answer, which is what holds the
//! run up.

use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

use futures_util::{Stream, StreamExt as _};
use diverge_sdk::civilization::lifecycle::Cause;
use diverge_sdk::civilization::tool_log::{self as log, Item};
use diverge_sdk::shared::mcp;
use diverge_sdk::shared::mcp::attest_request;
use diverge_sdk::shared::mcp::attestation;
use diverge_sdk::wire::encode::{json_fits, json_size};
use rmcp::model::{
    CallToolRequestParams, CallToolResult, ErrorData, GetMeta as _, ListResourcesResult, ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResult, ServerNotification,
};
use tokio::sync::Mutex;
use tokio::task::AbortHandle;

use super::{Entered, Outbox, Push, Served, decided, exposed, split};
use crate::containers::lifecycle::{Answer, Ask, End};
use crate::containers::start::Starting;
use crate::containers::{AskError, CallerStamp, Guard, Stamp, Key, ToolKey, ToolRun, events, tool_log, tools};
use crate::civilization::Civilization;

/// The notifications a container hears: every served tool's, and the
/// merged lists' changes, read off an [`Outbox`].
pub type Notifications = Pin<Box<dyn Stream<Item = Result<ServerNotification, ErrorData>> + Send>>;

/// Who is asking, and whose tools: the civilization, the container asking,
/// and its served set.
pub struct Context {
    /// The civilization.
    pub civilization: Arc<Civilization>,
    /// The container.
    pub user: Key,
    /// What the container is attested as on what it sends outward,
    /// read for each exchange, and recorded as in the graph. A tool
    /// container sends nothing outward.
    pub stamp: Stamp,
    /// The served set.
    pub served: Arc<Mutex<Served>>,
    /// What a served tool is deployed by, where an exchange here finds
    /// it down and starts it: an agent's own exchange is the agent
    /// active, and an exchange run as the agent is a connect.
    pub cause: Cause,
}

/// The served tool's run, as the live set holds it now, deployed now
/// if it holds none, as [`use_tool`](tools::use_tool) deploys one.
/// What deploys it is the context's cause. One case waits first: a
/// tool asked for by an agent whose own run is not live yet — its
/// container's exchange, come before its start is over. The rules:
///
/// 1. The exchange waits for the agent's start to be over, by its
///    start lock, and holds nothing once it is: the start waits for
///    no exchange of the container's, each of which is answered in a
///    task of its own, so the wait ends. A program that answers its
///    registration only once such an exchange is answered waits on
///    itself: its run does not start.
/// 2. A start that left the agent's run live: the exchange goes on as
///    any other, and finds the tool the start deployed, or
///    deploys it.
/// 3. A start that left none: the exchange is answered that the
///    agent's container did not start. Nothing is started for it — a
///    container that is gone asks for nothing.
///
/// The run found, the tool is named by it where it has no prefix yet:
/// rule 2 of [`Served`].
pub async fn running(context: &Context, key: ToolKey) -> Result<Arc<ToolRun>, String> {
    if context.served.lock().await.entry(key).is_none() {
        return Err("no tool is served under that prefix".to_string());
    }
    // Claimed, as rule 1 of `use_tool` claims it: a run its idle clock
    // has ended is not one to ask.
    if let Some(run) = context.civilization.live.tool_run(key).await
        && run.claim().await
    {
        context.served.lock().await.name(key, &run.name);
        return Ok(run);
    }
    if let Key::Agent(agent) = context.user
        && context.civilization.live.agent_run(agent).await.is_none()
    {
        // Rule 1.
        drop(Starting::hold(&context.civilization, Key::Agent(agent)).await);
        // Rule 3.
        if context.civilization.live.agent_run(agent).await.is_none() {
            return Err("the tool is not up: its agent's container did not start".to_string());
        }
    }
    let run = tools::use_tool(&context.civilization, key, context.cause).await.map_err(|error| error.to_string())?;
    {
        let mut served = context.served.lock().await;
        served.started();
        served.name(key, &run.name);
    }
    Ok(run)
}

/// The served tool's run as the live set holds it now, for the relay
/// of its notifications; `None` while it has none, or is not served.
async fn relayed(served: &Mutex<Served>, civilization: &Civilization, key: ToolKey) -> Option<Arc<ToolRun>> {
    if served.lock().await.entry(key).is_none() {
        return None;
    }
    civilization.live.tool_run(key).await
}

/// The refusal for a call or a read with no caller: a tool container
/// calls no tool — a tool has no tools, so nothing is ever
/// served to one, and no session could name it.
fn no_caller() -> ErrorData {
    ErrorData::invalid_params("a tool container calls no tool", None)
}

/// `list`, where it is within the limit as it is sent.
fn whole<T: serde::Serialize>(list: T, what: &str) -> Result<T, ErrorData> {
    match json_fits(&list) {
        true => Ok(list),
        false => Err(mcp::too_large(what)),
    }
}

/// Whether `params`, attested, may be asked of a tool on `caller`'s
/// session: the two are one value on the wire.
fn askable<T: serde::Serialize>(caller: &attestation::Caller, params: &T) -> bool {
    /// More than what names the two takes up.
    const NAMES: usize = 32;
    json_size(caller).zip(json_size(params)).is_some_and(|(caller, params)| caller + params + NAMES <= diverge_sdk::MAX_VALUE_SIZE)
}

/// The union of every served tool's tools, each name under its
/// prefix: every tool served as of this moment asked, and every one
/// waited for. A tool that does not answer lists nothing. Each ask is
/// in flight into its tool for as long as it takes.
pub async fn list_tools(context: &Context, _: Option<PaginatedRequestParams>) -> Result<ListToolsResult, ErrorData> {
    let Some(stamp) = context.stamp.caller() else {
        return Ok(ListToolsResult::with_all_items(Vec::new()));
    };
    let keys = context.served.lock().await.keys();
    let mut tools = Vec::new();
    for key in keys {
        let Ok(run) = running(context, key).await else {
            continue;
        };
        let Some(prefix) = context.served.lock().await.prefix(key) else {
            continue;
        };
        let mut params = PaginatedRequestParams::default();
        let caller = &stamp.attestation();
        attest_request(&mut params, caller);
        tool_log::session(&context.civilization, &run, stamp).await;
        let _flying = run.inflight.enter();
        match run.handle.list_tools(caller, Some(params)).await {
            Ok(result) => {
                run.touch();
                for mut tool in result.tools {
                    tool.name = exposed(&prefix, &tool.name).into();
                    run.attest(tool.meta.get_or_insert_default());
                    tools.push(tool);
                }
            }
            Err(_) => {}
        }
    }
    whole(ListToolsResult::with_all_items(tools), "the merged list of tools")
}

/// The union of every served tool's resources, verbatim.
pub async fn list_resources(context: &Context, _: Option<PaginatedRequestParams>) -> Result<ListResourcesResult, ErrorData> {
    let Some(stamp) = context.stamp.caller() else {
        return Ok(ListResourcesResult::with_all_items(Vec::new()));
    };
    let keys = context.served.lock().await.keys();
    let mut resources = Vec::new();
    for key in keys {
        let Ok(run) = running(context, key).await else {
            continue;
        };
        let mut params = PaginatedRequestParams::default();
        let caller = &stamp.attestation();
        attest_request(&mut params, caller);
        tool_log::session(&context.civilization, &run, stamp).await;
        let _flying = run.inflight.enter();
        match run.handle.list_resources(caller, Some(params)).await {
            Ok(result) => {
                run.touch();
                for mut resource in result.resources {
                    run.attest(resource.meta.get_or_insert_default());
                    resources.push(resource);
                }
            }
            Err(_) => {}
        }
    }
    whole(ListResourcesResult::with_all_items(resources), "the merged list of resources")
}

/// One call or read of the agent's begun in the tool, once no taking of
/// it is undecided; `None` where the agent is not served it, or is no
/// more. The set's lock is not held for the wait.
async fn entered(served: &Mutex<Served>, key: ToolKey) -> Option<Guard> {
    loop {
        let entered = served.lock().await.enter(key);
        match entered {
            Entered::In(guard) => return Some(guard),
            Entered::Leaving(leaving) => decided(leaving).await,
            Entered::None => return None,
        }
    }
}

/// The call, to the tool its prefix names, by the name that tool
/// knows: in flight into the tool from the ask to the answer, which
/// holds the tool's run up. It is counted as the agent's in the tool
/// from before the tool's run is looked for until it is answered —
/// rule 4 of [`Served`]. A tool being taken from the agent is waited
/// on: taken, it is no tool to call, and left, the call goes on. On the
/// graph once it reaches the run: one event from the container
/// to the tool, however the tool answers. On the tool's log, an
/// agent's call is kept once its tool's run is found — never before,
/// so its `active` follows the run's `deployed` — and its answer — the
/// result, or why there was none — once there is one, as
/// [`tool_log`] states; a call the run went down under is answered
/// there by the run's `undeployed`. The ask, from its keeping to its
/// answer's, runs in a task of its own, so a caller gone midway
/// leaves no ask open. A tool container's own call keeps nothing.
pub async fn call_tool(context: &Context, mut params: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
    let Some((prefix, name)) = split(&params.name) else {
        return Err(ErrorData::invalid_params(format!("no served tool is named {}", params.name), None));
    };
    let owner = context.served.lock().await.owner(prefix);
    let asked = match owner {
        Some(key) => entered(&context.served, key).await.map(|asking| (key, asking)),
        None => None,
    };
    let Some((key, asking)) = asked else {
        return Err(ErrorData::invalid_params(format!("no served tool is named {}", params.name), None));
    };
    let Some(stamp) = context.stamp.caller().cloned() else {
        return Err(no_caller());
    };
    let run = running(context, key).await.map_err(|error| ErrorData::internal_error(error, None))?;
    let name = name.to_string();
    let caller = stamp.attestation();
    let call = log::Call { caller: caller.clone(), name: name.clone(), arguments: params.arguments.clone() };
    params.name = name.into();
    let civilization = Arc::clone(&context.civilization);
    // The count is the ask's, held by its task: a caller gone midway
    // leaves the ask running, and the tool the agent's until it ends.
    tokio::spawn(async move {
        let _asking = asking;
        asked_call(civilization, stamp, caller, run, call, params).await
    })
    .await
        .unwrap_or_else(|error| Err(ErrorData::internal_error(error.to_string(), None)))
}

/// The call, attested, kept, routed and answered on `run`'s log. One
/// over the limit as it would be asked is neither kept nor asked.
async fn asked_call(
    civilization: Arc<Civilization>,
    stamp: CallerStamp,
    caller: attestation::Caller,
    run: Arc<ToolRun>,
    call: log::Call,
    mut params: CallToolRequestParams,
) -> Result<CallToolResult, ErrorData> {
    attest_request(&mut params, &caller);
    if !askable(&caller, &params) {
        return Err(mcp::too_large("the call's arguments"));
    }
    let ask = tool_log::begin(&civilization, &run, Item::Call(call), Ask::Call).await;
    let answered = routed_call(&civilization, &stamp, &caller, &run, params).await;
    let kept: Answer<Item> = match &answered {
        Ok(result) => {
            let result = result.clone();
            Answer::Kept(Box::new(|call| Item::CallResult(log::CallResult { call, result })))
        }
        Err(AskError::Interrupted) => Answer::Interrupted,
        Err(error) => {
            let error = tool_log::words(&error.to_string());
            Answer::Kept(Box::new(|call| Item::CallError(log::CallError { call, error })))
        }
    };
    tool_log::end(&civilization, &run, ask, kept).await;
    match answered {
        Ok(result) => Ok(result),
        Err(error) => Err(error.to_error_data(run.ending.lock().await.and_then(End::reason))),
    }
}

/// The call, routed: the event
/// recorded, and the tool asked on the caller's session.
async fn routed_call(civilization: &Arc<Civilization>, stamp: &CallerStamp, caller: &attestation::Caller, run: &Arc<ToolRun>, params: CallToolRequestParams) -> Result<CallToolResult, AskError> {
    tool_log::session(civilization, run, stamp).await;
    run.touch();
    let _flying = run.inflight.enter();
    events::record(civilization, &stamp.agent.sender(), &run.stamp.sender()).await;
    let mut result = run.handle.call_tool(caller, params).await?;
    run.attest(result.meta.get_or_insert_default());
    // Measured as it is kept and handed on.
    match json_fits(&result) {
        true => Ok(result),
        false => Err(AskError::TooLarge),
    }
}

/// The read, from the first served tool that answers it: on the graph
/// as one event from the container to that tool, and to no
/// tool that did not. On each running tool's log, an agent's read is
/// kept as it is asked, and its answer — the result, or why that tool
/// had none — as it comes, as [`tool_log`] states; a read the run went
/// down under is answered there by the run's `undeployed`. Each ask
/// runs in a task of its own, as a call's does, and is counted as the
/// agent's in that tool as a call is. Where no tool answers it, the
/// error is the last asked one's, as it is. A tool container's
/// own read keeps nothing.
pub async fn read_resource(context: &Context, params: ReadResourceRequestParams) -> Result<ReadResourceResult, ErrorData> {
    let Some(stamp) = context.stamp.caller().cloned() else {
        return Err(no_caller());
    };
    let keys = context.served.lock().await.keys();
    let mut last = None;
    for key in keys {
        let Some(asking) = entered(&context.served, key).await else {
            continue;
        };
        let Ok(run) = running(context, key).await else {
            continue;
        };
        let civilization = Arc::clone(&context.civilization);
        let stamp = stamp.clone();
        let asked = params.clone();
        let read = tokio::spawn(async move {
            let _asking = asking;
            let read = asked_read(civilization, stamp, Arc::clone(&run), asked).await;
            match read {
                Ok(result) => Ok(result),
                Err(error) => Err(error.to_error_data(run.ending.lock().await.and_then(End::reason))),
            }
        })
        .await
            .unwrap_or_else(|error| Err(ErrorData::internal_error(error.to_string(), None)));
        match read {
            Ok(result) => return Ok(result),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| ErrorData::invalid_params(format!("no served tool holds {}", params.uri), None)))
}

/// One read of one tool, kept, asked and answered on `run`'s log.
async fn asked_read(civilization: Arc<Civilization>, stamp: CallerStamp, run: Arc<ToolRun>, mut params: ReadResourceRequestParams) -> Result<ReadResourceResult, AskError> {
    let caller = stamp.attestation();
    attest_request(&mut params, &caller);
    if !askable(&caller, &params) {
        return Err(AskError::Other(mcp::too_large("the resource's URI").message.into_owned()));
    }
    tool_log::session(&civilization, &run, &stamp).await;
    let read = log::Read { caller: caller.clone(), uri: params.uri.clone() };
    let ask = tool_log::begin(&civilization, &run, Item::Read(read), Ask::Read).await;
    let _flying = run.inflight.enter();
    // Measured as it is kept and handed on.
    let answered = run.handle.read_resource(&caller, params).await.and_then(|mut result| {
        run.attest(result.meta.get_or_insert_default());
        match json_fits(&result) {
            true => Ok(result),
            false => Err(AskError::TooLarge),
        }
    });
    match answered {
        Ok(result) => {
            run.touch();
            events::record(&civilization, &stamp.agent.sender(), &run.stamp.sender()).await;
            let kept = result.clone();
            tool_log::end(&civilization, &run, ask, Answer::Kept(Box::new(|read| Item::ReadResult(log::ReadResult { read, result: kept })))).await;
            Ok(result)
        }
        Err(AskError::Interrupted) => {
            tool_log::end(&civilization, &run, ask, Answer::Interrupted).await;
            Err(AskError::Interrupted)
        }
        Err(error) => {
            let words = tool_log::words(&error.to_string());
            tool_log::end(&civilization, &run, ask, Answer::Kept(Box::new(|read| Item::ReadError(log::ReadError { read, error: words })))).await;
            Err(error)
        }
    }
}

/// One merged notification stream: the set's own word that the merged
/// lists changed, and every served tool's notifications, all into one
/// [`Outbox`] the stream reads. The rules:
///
/// 1. **The set's changes.** At every change of the set the merged tool
///    list and the merged resource list both changed, and both are
///    announced — whether or not the tool that came or went had any.
///    The set is followed by its revision, a watch: no change can be
///    missed by falling behind, and many are one wake.
/// 2. **A served tool's own list changes are the set's.** A tool saying
///    its tool list or its resource list changed is the merged list
///    changing, announced as the merged server's own. A tool's prompt
///    list changing is nothing: the merged server serves no prompts.
/// 3. **Everything else a tool says** is forwarded, attested as that
///    tool's: a resource update coalesced by its URI, the rest in
///    order — see [`Outbox`]. One over the limit is let go.
/// 4. **A relay per served tool**, started when the tool is served and
///    its run is up, ended when it leaves the set or its run ends, kept
///    in step at every change of the set and every start of a served
///    tool's run: a tool attached while the stream is open has its
///    notifications forwarded too, and a tool detached has them
///    forwarded no more.
/// 5. **A tool's stream ending or failing ends its relay alone.** Nothing
///    is forwarded for it; the relay is started again at the next
///    change, and the merged stream goes on.
/// 6. **The stream dropped ends everything behind it** — the set's
///    watcher, the supervisor and each relay — at once, not at their
///    next item.
pub async fn notifications(context: &Context) -> Notifications {
    let (outbox, notifications) = Outbox::open();
    let (mut revision, mut generation) = {
        let served = context.served.lock().await;
        (served.revision(), served.generation())
    };
    {
        // Rule 1.
        let outbox = Arc::clone(&outbox);
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    () = outbox.closed() => break,
                    changed = revision.changed() => {
                        if changed.is_err() {
                            break;
                        }
                        outbox.push(Push::Tools).await;
                        outbox.push(Push::Resources).await;
                    }
                }
            }
        });
    }
    // A tool container's context has no caller, and nothing served.
    let Some(stamp) = context.stamp.caller().cloned() else {
        return notifications;
    };
    let civilization = Arc::clone(&context.civilization);
    let served = Arc::clone(&context.served);
    tokio::spawn(async move {
        let mut relays: HashMap<ToolKey, AbortHandle> = HashMap::new();
        loop {
            let keys = served.lock().await.keys();
            relays.retain(|key, relay| {
                let kept = keys.contains(key) && !relay.is_finished();
                if !kept {
                    relay.abort();
                }
                kept
            });
            for key in keys {
                if relays.contains_key(&key) {
                    continue;
                }
                let Some(run) = relayed(&served, &civilization, key).await else {
                    continue;
                };
                tool_log::session(&civilization, &run, &stamp).await;
                let Ok(mut stream) = run.handle.notifications(&stamp.attestation()).await else {
                    continue;
                };
                let outbox = Arc::clone(&outbox);
                let relay = tokio::spawn(async move {
                    loop {
                        let item = tokio::select! {
                            () = outbox.closed() => break,
                            item = stream.next() => item,
                        };
                        // Rule 5.
                        let mut notification = match item {
                            Some(Ok(Some(notification))) => notification,
                            // One over the limit, which was not sent.
                            Some(Ok(None)) => continue,
                            Some(Err(_)) | None => break,
                        };
                        let push = match notification {
                            // Rule 2.
                            ServerNotification::ToolListChangedNotification(_) => Push::Tools,
                            ServerNotification::ResourceListChangedNotification(_) => Push::Resources,
                            ServerNotification::PromptListChangedNotification(_) => continue,
                            // Rule 3.
                            _ => {
                                run.attest(notification.get_meta_mut());
                                // Rule 3.
                                if !json_fits(&notification) {
                                    continue;
                                }
                                Push::Notification(notification)
                            }
                        };
                        outbox.push(push).await;
                    }
                });
                relays.insert(key, relay.abort_handle());
            }
            // The consumer gone ends the supervisor, whatever the set
            // does: `Served` owns the generation's sender, and never
            // drops it while the run lives.
            tokio::select! {
                () = outbox.closed() => break,
                changed = generation.changed() => {
                    if changed.is_err() {
                        break;
                    }
                }
            }
        }
        for relay in relays.into_values() {
            relay.abort();
        }
    });
    notifications
}
