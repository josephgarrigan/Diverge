//! The queue's driver: one task that owns the queue, the loop's
//! state, and every decision about what the agent's server
//! is asked.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use diverge_sdk::container_proxy::inside::agent::run::request::Request;
use diverge_sdk::container_proxy::outside::endpoints::agents::begin::server::response::INACTIVE;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;
use diverge_sdk::shared::containers::enqueue::request::{Item, Message};
use diverge_sdk::shared::error::Error;
use tokio::sync::{mpsc, oneshot};
use tokio::task::AbortHandle;

use super::{Batch, Cmd, Fate, Outcome, run};
use crate::program::Failed;
use crate::proxy::Proxy;

/// The batches handed to the run in flight — one `/enqueue` on the
/// wire — and not yet answered.
struct Delivering {
    /// The batches on the wire, in the order the queue held them.
    batches: Vec<Batch>,
    /// The `/enqueue` that carries them: its outcome, to come.
    outcome: oneshot::Receiver<Outcome>,
    /// The task making the call: aborted, the call is let go — rule 4
    /// of [`drive`].
    call: AbortHandle,
}

/// What a run was started on, which is what may join it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Chat messages: a loop, which chat messages join by `/enqueue`.
    Chat,
    /// One structured decision: decisions join it by `/enqueue`, one
    /// at a time; chat never does.
    Decision,
    /// Nothing, the program's own run: chat messages join it by
    /// `/enqueue`, as they join a chat run.
    Autonomous,
}

/// Whether a run is open.
enum Run {
    /// No run. The head of the queue starts one.
    Idle,
    /// `/run` is on the wire, with these batches as its content — the
    /// chat batches joined, or the one decision; their fates follow
    /// its answer.
    Starting(Vec<Batch>, Mode),
    /// A run is open, and its chunks are being relayed.
    Active(Mode),
}

/// What the driver owns. Invariants, kept by there being one task:
///
/// 1. Only the driver reads or writes any of this.
/// 2. A batch is in exactly one place until its fate is sent: the
///    queue, the batches being delivered, or a starting run's. A
///    batch is never split, and its messages stay in its order.
/// 3. The queue is in the order of the batches' indexes, always. A
///    batch reaches the driver with the index its enqueue carried,
///    and joins the back of the queue only once every index before
///    its own has: one that arrives early waits in `arrived`. The
///    batches that come back go to the front, in the order they held,
///    ahead of everything queued after them.
/// 4. What is sent is the head of the queue, by what the head is. A
///    run of chat batches at the head, as far as the first structured
///    decision, is sent whole and joined — in a `/run`, or in an
///    `/enqueue` to a chat run or the program's own — every batch's
///    messages in order, which the agent's server takes as one user
///    turn. A structured decision at the head is sent alone: in a
///    `/run` of its own with no run open, or in an `/enqueue` to an
///    open run a decision started.
/// 5. Chat and decisions never share a run. A decision at the head
///    waits for a chat run, or the program's own, to end; chat at the
///    head waits for a run a decision started to end. Nothing passes
///    the head: what is behind it waits with it.
/// 6. At most one call carrying messages is on the wire — a `/run` or
///    an `/enqueue` — so the agent's server receives every batch in
///    order, and batches that come back are never overtaken by a
///    newer one.
/// 7. A batch's fate is the answer to the call that carried it, and
///    the batches in one call share it: `Delivered` on the `/run`'s
///    `2xx` or the `/enqueue`'s `204`, the error on a refusal. Nothing
///    is withdrawn, and no fate waits for a turn.
/// 8. The driver never awaits the agent's server: every call is a
///    task of its own, reporting back on a channel.
/// 9. What the driver writes on the begin scope's main stream is
///    `Inactive`, the bare word, once per loop, after the loop's last
///    chunk. The `Active` and the chunks are [`run::relay`]'s.
struct Driver {
    queue: VecDeque<Batch>,
    /// Batches that reached the driver ahead of an index not yet
    /// seen, by index: invariant 3.
    arrived: BTreeMap<u64, Batch>,
    /// The index the next batch to join the queue carries: `0` at the
    /// begin, one more for each that has joined.
    next: u64,
    delivering: Option<Delivering>,
    run: Run,
    /// The loop in flight closed under an `/enqueue`, or would not
    /// take one: nothing more is sent to it, and the next loop starts
    /// on the queue once it ends.
    closed: bool,
    /// The program asked for a run of its own, and none has started
    /// on the asking yet. Asked again before one starts, it is still
    /// one run.
    autonomous: bool,
}

/// Start the driver for an agent container that has begun, and hand
/// back the channel the server's channels speak to it on.
pub fn driver(proxy: Arc<Proxy>, scope: Arc<ScopeHandle>) -> mpsc::UnboundedSender<Cmd> {
    let (sender, receiver) = mpsc::unbounded_channel();
    tokio::spawn(drive(proxy, scope, receiver));
    sender
}

/// The loop: one event, then the one post-step where runs are
/// launched and batches delivered.
///
/// The rules, by event:
///
/// 1. An enqueue's batch joins the back of the queue when its index
///    is the next, and every batch waiting on it after it; one ahead
///    of its turn waits.
/// 2. The `/run`'s answer: a `2xx` delivers every batch it carried
///    and starts the relay; anything else answers every one with the
///    error.
/// 3. The `/enqueue`'s outcome: `Delivered` delivers every batch it
///    carried. `Returned` — the run closed under it, or the agent's
///    server could not take it — puts the batches back at the front
///    of the queue, in the order they held, and closes the loop in
///    flight — where one still is — to further batches, so the next
///    `/run` starts on them. `Refused` answers every batch with the
///    error.
/// 4. The loop's end makes the run idle and open to batches again,
///    in the step that writes `Inactive`. An `/enqueue` still on the
///    wire was the ended loop's: an outcome already in is taken as
///    rule 3 takes it; otherwise the call is let go — a program that
///    held it, and ended its loop, is answered by nobody — and its
///    batches go back to the front, as `Returned` puts them, for the
///    next `/run`. An answer the program sends after it is not read.
/// 5. The program's ask for a run of its own is kept until a run
///    starts on it: one ask, however many times it is made before.
///
/// The post-step runs after EVERY event. While an `/enqueue` is on
/// the wire it sends nothing; otherwise, with
/// a queue or an ask, it sends as invariants 4 and 5 state: with
/// no run open, a `/run` — on the one structured decision at the head
/// of the queue; else, where the program asked for one, on nothing,
/// `{"type":"autonomous"}`; else on the chat batches at the head,
/// joined; with a chat run or a run of the program's own open and
/// not closed, one `/enqueue` of the chat batches at the head, where
/// there are any; with a decision's run open and not closed, one
/// `/enqueue` of the decision at the head, where there is one; and
/// nothing while a run is starting. That is what closes the race between a batch
/// and the loop's end: a loop ending before its batch's `409` leaves
/// the batch on the wire — and nothing launched — until the outcome
/// puts it back at the front of the queue, and the next post-step
/// launches; a
/// `409` before the loop's end closes the loop, and the drain is
/// launched once the end has come.
/// The command channel closing is the connection gone — every
/// channel that held a sender is over — and the driver ends with it;
/// the calls in flight end with the process.
async fn drive(proxy: Arc<Proxy>, scope: Arc<ScopeHandle>, mut commands: mpsc::UnboundedReceiver<Cmd>) {
    let mut driver = Driver {
        queue: VecDeque::new(),
        arrived: BTreeMap::new(),
        next: 0,
        delivering: None,
        run: Run::Idle,
        closed: false,
        autonomous: false,
    };
    let mut starting: Option<oneshot::Receiver<Result<reqwest::Response, Failed>>> = None;
    let mut ended: Option<oneshot::Receiver<()>> = None;
    // The last loop's `Inactive`, on its way: the next loop's
    // relay waits for it, so the main stream keeps its order.
    let mut word: Option<tokio::task::JoinHandle<()>> = None;

    loop {
        tokio::select! {
            command = commands.recv() => match command {
                None => break,
                Some(Cmd::Enqueue(index, batch)) => {
                    // Rule 1: held until its turn, then queued with
                    // every batch that waited on it.
                    driver.arrived.insert(index, batch);
                    while let Some(batch) = driver.arrived.remove(&driver.next) {
                        driver.queue.push_back(batch);
                        driver.next += 1;
                    }
                }
                // Rule 5.
                Some(Cmd::Autonomous) => driver.autonomous = true,
            },
            started = wait(starting.as_mut()), if starting.is_some() => {
                starting = None;
                let (batches, mode) = match std::mem::replace(&mut driver.run, Run::Idle) {
                    Run::Starting(batches, mode) => (batches, mode),
                    Run::Idle | Run::Active(_) => (Vec::new(), Mode::Chat),
                };
                match started {
                    Ok(Ok(response)) => {
                        for batch in batches {
                            let _ = batch.fate.send(Fate::Delivered);
                        }
                        ended = Some(run::relay(response, Arc::clone(&scope), word.take()));
                        driver.run = Run::Active(mode);
                    }
                    Ok(Err(error)) => {
                        for batch in batches {
                            let _ = batch.fate.send(Fate::from(error.clone()));
                        }
                    }
                    Err(_) => {
                        for batch in batches {
                            let _ = batch.fate.send(Fate::Error(died()));
                        }
                    }
                }
            },
            // However the relay ended — its word, or its task gone —
            // the loop is over.
            _ = wait(ended.as_mut()), if ended.is_some() => {
                ended = None;
                driver.run = Run::Idle;
                driver.closed = false;
                // Rule 4: the call still on the wire was the ended
                // loop's.
                if let Some(mut delivering) = driver.delivering.take() {
                    let outcome = match delivering.outcome.try_recv() {
                        Ok(outcome) => outcome,
                        Err(_) => {
                            delivering.call.abort();
                            Outcome::Returned
                        }
                    };
                    settle(&mut driver, delivering.batches, outcome);
                }
                // Sent on a task of its own: the main stream is paced
                // by the civilization's reading (see `credit`), and the
                // driver waiting on it would hold every
                // enqueue behind it. Order holds: the relay's last
                // frame went before `ended` fired, and the next loop's
                // relay waits for this one (`word`).
                let scope = Arc::clone(&scope);
                word = Some(tokio::spawn(async move {
                    scope.send_response(&[INACTIVE]).await;
                }));
            },
            outcome = wait(driver.delivering.as_mut().map(|delivering| &mut delivering.outcome)), if driver.delivering.is_some() => {
                let Some(Delivering { batches, .. }) = driver.delivering.take() else {
                    continue;
                };
                // Rule 3.
                settle(&mut driver, batches, outcome.unwrap_or(Outcome::Returned));
            },
        }

        // The post-step: the only place a run is launched or a batch
        // delivered.
        if driver.delivering.is_none() && (!driver.queue.is_empty() || driver.autonomous) {
            match driver.run {
                // Invariant 4: no run open, so one starts — on the one
                // decision at the head, alone; else on nothing, where
                // the program asked for a run of its own; else on the
                // chat batches as far as the first decision, joined.
                Run::Idle => {
                    let decision = match driver.queue.front().map(|batch| &batch.item) {
                        Some(Item::StructuredDecisions(decision)) => Some(decision.clone()),
                        _ => None,
                    };
                    match decision {
                        Some(decision) => {
                            let batches: Vec<Batch> = driver.queue.pop_front().into_iter().collect();
                            starting = Some(run::start(Arc::clone(&proxy), Request::StructuredDecisions(decision)));
                            driver.run = Run::Starting(batches, Mode::Decision);
                        }
                        None if driver.autonomous => {
                            driver.autonomous = false;
                            starting = Some(run::start(Arc::clone(&proxy), Request::Autonomous));
                            driver.run = Run::Starting(Vec::new(), Mode::Autonomous);
                        }
                        None => {
                            let batches = chats(&mut driver.queue);
                            starting = Some(run::start(Arc::clone(&proxy), Request::Chat { messages: messages(&batches) }));
                            driver.run = Run::Starting(batches, Mode::Chat);
                        }
                    }
                }
                // Invariants 4 and 5: a chat run, or a run of the
                // program's own, takes the chat batches at the head,
                // and a decision there waits for its end.
                Run::Active(Mode::Chat | Mode::Autonomous) if !driver.closed => {
                    let batches = chats(&mut driver.queue);
                    if !batches.is_empty() {
                        let (outcome, call) = super::deliver(Arc::clone(&proxy), Item::Chat { messages: messages(&batches) });
                        driver.delivering = Some(Delivering { batches, outcome, call });
                    }
                }
                // Invariants 4 and 5: a decision's run takes the
                // decision at the head, alone, and chat there waits
                // for its end.
                Run::Active(Mode::Decision) if !driver.closed => {
                    if driver.queue.front().is_some_and(Batch::is_decision)
                        && let Some(batch) = driver.queue.pop_front()
                    {
                        let (outcome, call) = super::deliver(Arc::clone(&proxy), batch.item.clone());
                        driver.delivering = Some(Delivering { batches: vec![batch], outcome, call });
                    }
                }
                // A run starting takes nothing yet, and a closed one
                // nothing more.
                Run::Starting(..) | Run::Active(_) => {}
            }
        }
    }
}

/// Rule 3: the batches of one `/enqueue`, settled by its outcome.
fn settle(driver: &mut Driver, batches: Vec<Batch>, outcome: Outcome) {
    match outcome {
        Outcome::Delivered => {
            for batch in batches {
                let _ = batch.fate.send(Fate::Delivered);
            }
        }
        Outcome::Refused(error) => {
            for batch in batches {
                let _ = batch.fate.send(Fate::from(error.clone()));
            }
        }
        Outcome::Returned => {
            // Nothing more for this loop: the next starts on the
            // batches. A loop that has ended already is not closed: the
            // flag is the loop in flight's, and would otherwise shut the
            // next one.
            driver.closed = matches!(driver.run, Run::Active(_));
            // Back at the front, in the order they held: the last
            // first, so the first ends up first, ahead of anything that
            // came after them.
            for batch in batches.into_iter().rev() {
                driver.queue.push_front(batch);
            }
        }
    }
}

/// The chat batches at the head of the queue, taken: every one as far
/// as the first structured decision, in order. None where the head is
/// a decision.
fn chats(queue: &mut VecDeque<Batch>) -> Vec<Batch> {
    let mut taken = Vec::new();
    while queue.front().is_some_and(|batch| !batch.is_decision()) {
        taken.extend(queue.pop_front());
    }
    taken
}

/// Chat batches as the loop is asked them: every message of every
/// batch, under its key, the batches in the order the queue held them
/// and each batch's messages in its own. A structured decision among
/// them has no messages and adds none; [`chats`] hands this none.
fn messages(batches: &[Batch]) -> Vec<Message> {
    batches
        .iter()
        .flat_map(|batch| match &batch.item {
            Item::Chat { messages } => messages.clone(),
            Item::StructuredDecisions(_) => Vec::new(),
        })
        .collect()
}

/// The slot's answer, or forever when there is no slot: a branch
/// that is disabled is never polled, and this is what it would poll.
async fn wait<T>(slot: Option<&mut oneshot::Receiver<T>>) -> Result<T, oneshot::error::RecvError> {
    match slot {
        Some(receiver) => receiver.await,
        None => std::future::pending().await,
    }
}

/// The task that was to start the run ended without saying how.
fn died() -> Error {
    Error(serde_json::json!({
        "kind": "agent",
        "error": "the call that was to start the run died",
    }))
}
