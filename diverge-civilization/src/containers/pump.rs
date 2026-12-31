//! The agent's conversation, off the run into its log; and the two
//! words that bracket each loop.

use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use diverge_sdk::civilization::agent_log::{self as log, Item};
use diverge_sdk::provider::endpoints::containers::agents::run::client::execute::{Event, ExecuteStream};
use diverge_sdk::provider::endpoints::containers::agents::run::server::response::AgenticLoopChunk;
use diverge_sdk::provider::endpoints::containers::client::WaitError;
use diverge_sdk::wire::encode::json_fits;
use futures_util::{FutureExt as _, StreamExt as _};
use tokio::sync::oneshot;

use super::lifecycle::{self, End};
use super::{AgentRun, Decisions, Ended, activity, stop};
use crate::civilization::Civilization;
use crate::logs;
use crate::store::AgentId;

/// Read the run's stream to its end: every chunk kept, the agent
/// attested under its `_meta` — a user part as its sender's, by the
/// key the message was enqueued under — the loop's begin and end kept
/// as whether a loop runs, and what that makes of the agent's activity
/// kept in the log before anything after it is read, so that no loop's
/// items land past its `inactive` or before it is there (the rest of
/// the agent's activity, and its hold on its tools, is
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
pub async fn pump(civilization: Arc<Civilization>, run: Arc<AgentRun>, stream: ExecuteStream) {
    // Rules 1 and 3.
    let ended = match AssertUnwindSafe(read(&civilization, &run, stream)).catch_unwind().await {
        Ok(ended) => ended,
        Err(_) => {
            let words = "the civilization's reader of the run panicked".to_string();
            kept(
                &civilization,
                &run,
                crate::logs::agent_error(diverge_sdk::shared::error::Error(serde_json::json!({
                    "kind": "run",
                    "error": words,
                }))),
                None,
            )
            .await;
            Ended::Failed(words)
        }
    };
    run.end_as(End::Unexpected(ended.reason())).await;
    stop::end_agent(civilization, run);
}

/// Rule 1 of [`pump`]: the stream read to its end, and how it ended.
async fn read(civilization: &Arc<Civilization>, run: &Arc<AgentRun>, mut stream: ExecuteStream) -> Ended {
    let mut ended = Ended::Finished;
    while let Some(event) = stream.next().await {
        match event {
            Ok(Event::Chunk(mut chunk)) => {
                chunk.attest(&run.stamp.attestation());
                // Measured as it is kept: one over the limit is what the
                // proxy says one is.
                if !json_fits(&chunk) {
                    too_large(civilization, run).await;
                    continue;
                }
                match chunk {
                    // A structured decision, or its answers: numbered
                    // under the lock of the log, as it is written, so
                    // that both are of one stretch of work. The answers are given
                    // their `choice` and `score` here, as they are
                    // written: the agent's program states neither.
                    AgenticLoopChunk::UserStructuredDecisions(chunk) => {
                        let (sender, echo) = echoed(run, &chunk.decision.key).await;
                        let make = move |decisions: &mut Decisions, stretch| {
                            let id = decisions.decision(stretch, &chunk.decision.key);
                            Item::UserStructuredDecisions(log::UserStructuredDecisions { id, sender, chunk })
                        };
                        if let Err(error) = numbered(civilization, run, make, echo).await {
                            ended = failed(civilization, run, error.to_string()).await;
                            break;
                        }
                    }
                    AgenticLoopChunk::StructuredDecisionsResponse(chunk) => {
                        let make = move |decisions: &mut Decisions, stretch| {
                            let id = decisions.response(stretch, chunk.key.as_deref());
                            Item::StructuredDecisionsResponse(log::StructuredDecisionsResponse::new(id, chunk))
                        };
                        if let Err(error) = numbered(civilization, run, make, None).await {
                            ended = failed(civilization, run, error.to_string()).await;
                            break;
                        }
                    }
                    mut chunk => {
                        let (sender, echo) = match user_key(&chunk) {
                            Some(key) => echoed(run, key).await,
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
                        kept(civilization, run, item, echo).await;
                    }
                }
            }
            Ok(Event::TooLarge) => too_large(civilization, run).await,
            Ok(Event::Active) => {
                run.loop_active.send_replace(true);
                run.touch();
                activity::kept(civilization, run).await;
            }
            Ok(Event::Inactive) => {
                run.loop_active.send_replace(false);
                run.touch();
                activity::kept(civilization, run).await;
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
                ended = failed(civilization, run, error.to_string()).await;
                break;
            }
        }
    }
    ended
}

/// One chunk over [`MAX_VALUE_SIZE`](diverge_sdk::MAX_VALUE_SIZE), whoever
/// found it so: an `error` item in its place, and the agent goes on.
async fn too_large(civilization: &Civilization, run: &AgentRun) {
    let error = diverge_sdk::shared::error::Error::too_large("agent", "one piece of the agent's output");
    kept(civilization, run, crate::logs::agent_error(error), None).await;
}

/// A failure that ends the run: kept as a `run` error item, and the
/// end it makes.
async fn failed(civilization: &Civilization, run: &AgentRun, words: String) -> Ended {
    kept(
        civilization,
        run,
        crate::logs::agent_error(diverge_sdk::shared::error::Error(serde_json::json!({
            "kind": "run",
            "error": words,
        }))),
        None,
    )
    .await;
    Ended::Failed(words)
}

/// A structured decision, or answers to one, kept as `make` makes it of
/// where the numbering stands and of the stretch of the run's work it is
/// kept in: see [`Decisions`]. The first of a run has the highest id read
/// from the log, once what waits to be written there is. A log that
/// cannot be read is the run's failure: numbering from less would give an
/// id the log already holds again.
async fn numbered(
    civilization: &Civilization,
    run: &AgentRun,
    make: impl FnOnce(&mut Decisions, Option<u64>) -> Item + Send + 'static,
    echo: Option<oneshot::Sender<u64>>,
) -> Result<(), logs::Error> {
    let mut held = run.decisions.lock().await;
    let mut decisions = match held.take() {
        Some(decisions) => decisions,
        None => {
            run.log.flush(&civilization.logs).await?;
            Decisions::new(logs::highest_decision(&civilization.store, run.id).await?)
        }
    };
    let make = move |stretch| {
        let item = make(&mut decisions, stretch);
        (item, decisions)
    };
    *held = lifecycle::note_within(&civilization.logs, &run.log, run.epoch, make, echo).await;
    Ok(())
}

/// Who sent the message enqueued under `key`, and — for the first item
/// kept under it — where its echo is said: rule 4 of
/// [`Message`](super::Message). Neither, for a key the run does not
/// hold. The message is on its way no more — its rule 5: this is read
/// on the stream its loop's beginning came on, after it, so the agent
/// is active by now.
async fn echoed(run: &AgentRun, key: &str) -> (Option<diverge_sdk::civilization::creator::Creator>, Option<oneshot::Sender<u64>>) {
    match run.messages.lock().await.get_mut(key) {
        Some(message) => {
            message.arriving = None;
            (Some(message.sender.clone()), message.echo.take())
        }
        None => (None, None),
    }
}

/// One item onto the run's log — the one it took at its start — under
/// its live lock, and the watchers told. `echo` is who is told its
/// `logs_index`, once it is written: the message's sender, where the
/// item is the message's echo. An item the log never keeps is no echo,
/// and the sender is dropped unsaid.
async fn kept(civilization: &Civilization, run: &AgentRun, item: Item, echo: Option<oneshot::Sender<u64>>) {
    lifecycle::note(&civilization.logs, &run.log, item, echo).await;
}

/// One item onto the log of the agent with the id, running or not; a
/// deleted agent's keeps nothing.
pub async fn append_for(civilization: &Civilization, id: AgentId, item: Item) {
    let log = civilization.live.log(&civilization.logs, &civilization.store, id).await;
    lifecycle::note(&civilization.logs, &log, item, None).await;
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
