//! The agent's conversation, off the run into its log; and the two
//! words that bracket each loop.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use diverge_sdk::daemon::agent_log::{self as log, Item};
use diverge_sdk::provider::endpoints::containers::agents::run::client::execute::{Event, ExecuteStream};
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::AgenticLoopChunk;
use diverge_sdk::provider::endpoints::containers::client::WaitError;
use futures_util::{FutureExt as _, StreamExt as _};
use tokio::sync::oneshot;

use super::lifecycle::{self, End};
use super::{AgentRun, Decisions, Ended, stop};
use crate::daemon::Daemon;
use crate::logs;
use crate::store::AgentId;

/// Read the run's stream to its end: every chunk kept, the agent
/// attested under its `_meta` — a user part as its sender's, by the
/// key the message was enqueued under — the loop's begin and end kept
/// as whether a loop runs (what that makes of the agent's activity,
/// and of its hold on its tools, is
/// [`activity`](super::activity)'s) — nothing is started here: every
/// tool the agent is served was deployed before the message that
/// began the loop was delivered, and this task only reads — the
/// container's
/// inactive, the delivered messages swept as rule 3 of
/// [`Message`](super::Message) states —
/// and the stream's end or error the run over, told as the end it was
/// unless whoever ended the run said first: the connection gone the
/// provider lost, kept as no error; a finish the run exited; any other
/// failure kept as an `Error` item and the run failed. The end is
/// handed to a task of its own — see
/// [`end_agent`](stop::end_agent).
///
/// The pump is the one owner of the run's stream, so the run is let go
/// of only where this says. The rules:
///
/// 1. **The stream ends: the run ends.** Its finish, the connection, a
///    frame that cannot be read, the provider's error, the log that
///    cannot be read back to number a structured decision: each is the end
///    of the run, kept as above, and the run taken down.
/// 2. **The pump is aborted: the run was stopped.** Only the run's own
///    end aborts it — [`down_agent`](stop::ended_agent), once the run is
///    no longer live — and that end has already told the container to
///    stop; the stream dropped with the task sends nothing more of use.
/// 3. **The pump panics: the run failed.** The stream is dropped as the
///    panic unwinds, which sends the run's cancel, and the end is kept
///    as a failure, an `Error` item in the log first, and the run taken
///    down, as any other failure is: a run whose stream is gone is
///    never left live.
/// 4. **Nothing else lets the stream go.** It is moved into the pump
///    once, when the run is live, and read here and nowhere else.
pub async fn pump(daemon: Arc<Daemon>, run: Arc<AgentRun>, stream: ExecuteStream) {
    // Rules 1 and 3.
    let ended = match AssertUnwindSafe(read(&daemon, &run, stream)).catch_unwind().await {
        Ok(ended) => ended,
        Err(_) => {
            let words = "the daemon's reader of the run panicked".to_string();
            let _ = append(
                &daemon,
                &run,
                Item::Error(log::Error {
                    r#type: Default::default(),
                    error: diverge_sdk::shared::error::Error(serde_json::json!({
                        "kind": "run",
                        "error": words,
                    })),
                }),
            )
            .await;
            Ended::Failed(words)
        }
    };
    run.end_as(End::Unexpected(ended.reason())).await;
    stop::end_agent(daemon, run);
}

/// Rule 1 of [`pump`]: the stream read to its end, and how it ended.
async fn read(daemon: &Arc<Daemon>, run: &Arc<AgentRun>, mut stream: ExecuteStream) -> Ended {
    let (daemon, run) = (daemon.as_ref(), run.as_ref());
    let mut ended = Ended::Finished;
    while let Some(event) = stream.next().await {
        match event {
            Ok(Event::Chunk(mut chunk)) => {
                chunk.attest(&run.attestation);
                match chunk {
                    // A structured decision, or its answers: numbered,
                    // under the one lock, so the ids follow the order
                    // the items are written in. The answers are given
                    // their `choice` and `score` here, as they are
                    // written: the agent's program states neither.
                    AgenticLoopChunk::UserStructuredDecisions(chunk) => {
                        let (sender, echo) = echoed(&run, &chunk.decision.key).await;
                        let mut decisions = run.decisions.lock().await;
                        let id = match numbering(&daemon, &run, &mut decisions).await {
                            Ok(numbering) => numbering.decision(),
                            Err(error) => {
                                ended = failed(&daemon, &run, error.to_string()).await;
                                break;
                            }
                        };
                        let item = Item::UserStructuredDecisions(log::UserStructuredDecisions { id, sender, chunk });
                        say(echo, kept(&daemon, &run, item).await);
                    }
                    AgenticLoopChunk::StructuredDecisionsResponse(chunk) => {
                        let mut decisions = run.decisions.lock().await;
                        let id = match numbering(&daemon, &run, &mut decisions).await {
                            Ok(numbering) => numbering.response(),
                            Err(error) => {
                                ended = failed(&daemon, &run, error.to_string()).await;
                                break;
                            }
                        };
                        let item = Item::StructuredDecisionsResponse(log::StructuredDecisionsResponse::new(id, chunk));
                        let _ = append(&daemon, &run, item).await;
                    }
                    mut chunk => {
                        let (sender, echo) = match user_key(&chunk) {
                            Some(key) => echoed(&run, key).await,
                            None => (None, None),
                        };
                        let item = match sender {
                            Some(sender) => Item::User(log::User { sender, chunk }),
                            // No sender was found by it, so the key
                            // names nothing: it is not kept.
                            None => {
                                forget_key(&mut chunk);
                                Item::Chunk(chunk)
                            }
                        };
                        say(echo, kept(&daemon, &run, item).await);
                    }
                }
            }
            Ok(Event::Active) => {
                run.loop_active.send_replace(true);
                run.touch();
            }
            Ok(Event::Inactive) => {
                run.loop_active.send_replace(false);
                run.touch();
                // Counted before the sweep, which takes the messages'
                // lock: rule 5 of `Message`.
                run.inactives.send_modify(|read| *read += 1);
                run.sweep_messages().await;
            }
            Err(WaitError::Closed) => {
                ended = Ended::Closed;
                break;
            }
            Err(error) => {
                ended = failed(&daemon, &run, error.to_string()).await;
                break;
            }
        }
    }
    ended
}

/// A failure that ends the run: kept as a `run` error item, and the
/// end it makes.
async fn failed(daemon: &Daemon, run: &AgentRun, words: String) -> Ended {
    let _ = append(
        daemon,
        run,
        Item::Error(log::Error {
            r#type: Default::default(),
            error: diverge_sdk::shared::error::Error(serde_json::json!({
                "kind": "run",
                "error": words,
            })),
        }),
    )
    .await;
    Ended::Failed(words)
}

/// Where the numbering of the agent's structured decisions stands,
/// read back from its log the first time a run needs it: the highest
/// id any decision or response there has, and the latest decision's
/// where no response follows it. A log that cannot be read is the
/// run's failure: numbering from nothing would give an id the log
/// already holds again.
async fn numbering<'a>(daemon: &Daemon, run: &AgentRun, decisions: &'a mut Option<Decisions>) -> Result<&'a mut Decisions, logs::Error> {
    if decisions.is_none() {
        let mut read = Decisions::default();
        let kept = logs::read(&daemon.logs, run.id, 1, u64::MAX).await?;
        for entry in kept {
            match entry.item {
                Item::UserStructuredDecisions(item) => {
                    read.highest = Some(read.highest.map_or(item.id, |highest| highest.max(item.id)));
                    read.open = Some(item.id);
                }
                Item::StructuredDecisionsResponse(item) => {
                    read.highest = Some(read.highest.map_or(item.id, |highest| highest.max(item.id)));
                    read.open = None;
                }
                _ => {}
            }
        }
        *decisions = Some(read);
    }
    Ok(decisions.get_or_insert_default())
}

/// Who sent the message enqueued under `key`, and — for the first item
/// kept under it — where its echo is said: rule 4 of
/// [`Message`](super::Message). Neither, for a key the run does not
/// hold. The message is on its way no more — its rule 5: this is read
/// on the stream its loop's beginning came on, after it, so the agent
/// is active by now.
async fn echoed(run: &AgentRun, key: &str) -> (Option<diverge_sdk::daemon::creator::Creator>, Option<oneshot::Sender<u64>>) {
    match run.messages.lock().await.get_mut(key) {
        Some(message) => {
            message.arriving = None;
            (Some(message.sender.clone()), message.echo.take())
        }
        None => (None, None),
    }
}

/// The echo said, where this item is one and it was kept: its
/// `logs_index`. An item the log did not keep is no echo, and the
/// sender is dropped unsaid.
fn say(echo: Option<oneshot::Sender<u64>>, index: Option<u64>) {
    if let (Some(echo), Some(index)) = (echo, index) {
        let _ = echo.send(index);
    }
}

/// One item onto the run's log — the one it took at its start — under
/// its live lock, and the watchers told: its `logs_index`, or `None`
/// where the log kept nothing.
async fn kept(daemon: &Daemon, run: &AgentRun, item: Item) -> Option<u64> {
    lifecycle::note(daemon.logs.clone(), run.id, Arc::clone(&run.log), item).await
}

/// One item onto the run's log, as [`kept`] keeps it.
pub async fn append(daemon: &Daemon, run: &AgentRun, item: Item) -> Result<(), logs::Error> {
    let _ = kept(daemon, run, item).await;
    Ok(())
}

/// One item onto the log of the agent with the id, running or not; a
/// deleted agent's keeps nothing.
pub async fn append_for(daemon: &Daemon, id: AgentId, item: Item) -> Result<(), logs::Error> {
    let log = daemon.live.log(&daemon.store, id).await;
    let _ = lifecycle::note(daemon.logs.clone(), id, log, item).await;
    Ok(())
}

/// The key a user part carries: the message it landed from.
fn user_key(chunk: &AgenticLoopChunk) -> Option<&str> {
    match chunk {
        AgenticLoopChunk::UserTextContent(part) => part.key.as_deref(),
        AgenticLoopChunk::UserImageContent(part) => part.key.as_deref(),
        AgenticLoopChunk::UserAudioContent(part) => part.key.as_deref(),
        AgenticLoopChunk::UserResource(part) => part.key.as_deref(),
        AgenticLoopChunk::UserResourceLink(part) => part.key.as_deref(),
        _ => None,
    }
}

/// Take the key off a user part: what is done to one no sender was
/// found by, before it is kept. The rules:
///
/// 1. **A key is kept only beside its sender.** The message a key
///    names is enqueued before any part of it can be streamed, so a
///    key that finds no message when its part is kept never will.
/// 2. **A part with no key, and a part whose key found nothing, are
///    kept alike**: as a chunk, with neither. The second is what a
///    program says of a message that went into another run than this
///    one, or of none.
/// 3. **Any other chunk is left as it is.**
fn forget_key(chunk: &mut AgenticLoopChunk) {
    match chunk {
        AgenticLoopChunk::UserTextContent(part) => part.key = None,
        AgenticLoopChunk::UserImageContent(part) => part.key = None,
        AgenticLoopChunk::UserAudioContent(part) => part.key = None,
        AgenticLoopChunk::UserResource(part) => part.key = None,
        AgenticLoopChunk::UserResourceLink(part) => part.key = None,
        _ => {}
    }
}
