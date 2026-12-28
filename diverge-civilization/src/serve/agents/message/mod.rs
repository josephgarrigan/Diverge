//! Asking an agent something: a chat message, or a structured
//! decision.
//!
//! One request, of two kinds, which share who may send and how the
//! agent is found — [`judged`] — and part ways at what the agent's
//! image's document is held to: [`chat`], [`structured_decisions`].
//! Both admit to the agent's one outbox, in the order the civilization read
//! them: [`arrive`] gives each its place as it is read, and
//! [`Arrivals`](crate::containers::Arrivals) keeps the order.
//! Unwatched, the answer is the fate; watched, it is [`watch`]'s.

use std::sync::Arc;

use diverge_sdk::civilization::creator::Creator;
use diverge_sdk::civilization::endpoints::agents::message::client::request::{self, Addressee};
use diverge_sdk::civilization::endpoints::agents::message::server::response::Frame;
use diverge_sdk::civilization::grant::agents::Over;
use diverge_sdk::civilization::reference;
use diverge_sdk::shared::containers::info::Document;
use diverge_sdk::shared::error::Error;
use diverge_sdk::wire::server::scope_handle::ScopeHandle;

use self::sink::Sink;
use super::state;
use crate::containers::{Arrival, Spellings, Target, Written, message};
use crate::civilization::Civilization;
use crate::judge::{self, Standing, Who};
use crate::serve::reply;
use crate::store::{self, agents, agents_templates, image_info};

pub mod chat;
pub mod sink;
pub mod structured_decisions;
pub mod watch;

/// A request's place in its agent's order, taken as the request is
/// read off its connection and before the next is read there — rule 1
/// of [`Arrivals`](crate::containers::Arrivals). The rules:
///
/// 1. **A message alone.** `None` for a payload that is no message
///    request, and for one that does not read: only whom it is for is
///    read here — [`Addressee`] — and nothing of its content.
/// 2. **Not one relayed on.** A message that carries a `relay` is
///    ordered by the civilization it is relayed to, and is given no place
///    here: it is handed on in the order it was read — see
///    [`Relays`](crate::serve::relay::Relays) — and read there in
///    that order.
/// 3. **The agent** is not yet known: the request is kept with what it
///    wrote, until its lookups say which agent that is.
pub async fn arrive(civilization: &Arc<Civilization>, payload: &[u8]) -> Option<Arrival> {
    // Rule 1.
    let addressee = Addressee::peek(payload)?;
    // Rule 2.
    if addressee.relay.is_some_and(|relay| !relay.0.is_empty()) {
        return None;
    }
    // Rule 3.
    Some(civilization.live.arrivals.unresolved(Written::of(&addressee.agent)).await)
}

/// Serve the request and finish the scope. `arrival` is the request's
/// place in its agent's order, which the message is admitted in.
pub async fn handle(scope: ScopeHandle, frame: request::Frame, arrival: Option<Arrival>, who: Who, civilization: &Arc<Civilization>) {
    serve(&scope, frame, arrival, who, civilization).await;
    scope.send_response_finish().await;
}

/// `Forbidden` with no `message` grant at all, or for an agent the
/// grants do not reach; the error for an agent that is not there; the
/// refusal the agent's image's document makes of the request, by its
/// kind — [`chat::held`], [`structured_decisions::held`]; else the
/// request admitted to the agent's outbox, and answered: unwatched,
/// with its fate — `Delivered` once the agent's program has it, or
/// the error: a container that could not be started, or the
/// container's own — and watched, as [`watch::watch`] states. Nothing
/// takes a message back. The rules of the admission, which make an
/// agent take its messages in the order the civilization read them:
///
/// 1. **The lookups first, and at once.** Who sends, the agent named
///    and what the grants make of it are read as the handler starts,
///    each message's beside every other's: [`judged`], which moves
///    the message into its agent's queue as soon as the agent's row
///    is read.
/// 2. **Then the turn.** The message waits for its turn — every
///    message for this agent the civilization read before it admitted or
///    let go — and is admitted to the outbox: [`message::admit`].
/// 3. **Then it leaves the queue**, and only what comes of the message
///    is waited for.
/// 4. **It leaves before anything is answered.** A message refused
///    leaves the order before its answer is written, so a requester
///    that reads slowly holds nobody's place: rule 6 of
///    [`Arrivals`](crate::containers::Arrivals).
/// 5. **A fate never said** — the agent's pump died with the message
///    waiting — is the civilization's error.
async fn serve(scope: &ScopeHandle, frame: request::Frame, arrival: Option<Arrival>, who: Who, civilization: &Arc<Civilization>) {
    let named = frame.agent.clone();
    // A message is given its place as it is read: one that reaches
    // here with none was not read as one there, and is not admitted
    // out of order.
    let Some(mut arrival) = arrival else {
        return reply::reply(scope, &Frame::Error(reply::failure(&"the message could not be given its place in the agent's order"))).await;
    };
    let (agent, sender, document) = match judged(scope, &named, who, civilization, &mut arrival).await {
        Ok(judged) => judged,
        Err(refused) => {
            // Rule 4.
            arrival.leave().await;
            return match refused {
                Refused::Forbidden => reply::reply(scope, &Frame::Forbidden).await,
                Refused::Error(error) => reply::reply(scope, &Frame::Error(error)).await,
            };
        }
    };
    admitted(&Sink(scope), civilization, agent, sender, document, frame.message, frame.watch, arrival).await;
}

/// Rules 2 to 5 of [`serve`], for a message whose agent is found and
/// which is in that agent's queue: held to what the agent's image
/// takes, admitted in its turn, and answered on `sink`.
#[allow(clippy::too_many_arguments)]
pub(super) async fn admitted(
    sink: &Sink<'_>,
    civilization: &Arc<Civilization>,
    agent: agents::Agent,
    sender: Creator,
    document: Option<Document>,
    asked: request::Message,
    watched: Option<bool>,
    mut arrival: Arrival,
) {
    let (held, what) = match asked {
        request::Message::Chat { content } => (chat::held(&agent, document.as_ref(), &content), message::What::Chat(content)),
        request::Message::StructuredDecisions { content, questions } => (
            structured_decisions::held(&agent, document.as_ref(), &content, &questions),
            message::What::Decision { content, questions },
        ),
    };
    if let Err(answer) = held {
        // Rule 4.
        arrival.leave().await;
        return sink.send(&answer).await;
    }
    let id = agent.id;
    // Subscribed before the message is admitted, and the handle let
    // go: nothing the log takes of the message is missed, and the
    // agent's deletion — the sender gone — ends the watch.
    let latest = match watched {
        Some(true) => {
            let log = civilization.live.log(&civilization.store, id).await;
            Some(log.latest.subscribe())
        }
        _ => None,
    };
    // Rule 2.
    let spellings = Spellings::of(&agent);
    arrival.turn(&spellings).await;
    let admitted = message::admit(civilization, agent, what, sender).await;
    // Rule 3.
    arrival.leave().await;
    match latest {
        Some(latest) => watch::watch(sink, civilization, id, admitted, latest).await,
        None => {
            let answer = match admitted.fate.await {
                Ok(message::Fate::Delivered) => Frame::Delivered,
                Ok(message::Fate::Error(error)) => Frame::Error(error),
                Err(_) => Frame::Error(reply::failure(&"the message's delivery ended before its fate was known")),
            };
            sink.send(&answer).await;
        }
    }
}

/// Why the agent was not found for the sender: the answer either
/// request gives, in its own frame.
pub enum Refused {
    /// No `message` grant at all, or none reaching the agent.
    Forbidden,
    /// The agent is not there, or the store failed.
    Error(Error),
}

/// The agent `reference` names, who sends to it, and the document on
/// record for its template's image — `None` when the template is gone
/// or its image has none on record — once the grants let the request
/// through, the scope then told so; else why not. The grant is
/// `message` over agents, for a chat message and a structured decision
/// alike. The rules of the agent's row, which the order rests on:
///
/// 1. **Read under the name guard, and filed there.** The row is read
///    and the message moved into that agent's queue under
///    [`reading`](crate::containers::Arrivals::reading), which a
///    rename waits for: so a message that read the agent by a name is
///    in the queue before that name can be another's.
/// 2. **Nothing else under it.** The guard is taken with the database
///    connection already in hand, covers the one read and the move,
///    and is let go before anything else is read.
/// 3. **Refused after it is filed** — a grant that does not reach the
///    agent — the message is still in the queue: the caller takes it
///    out before it answers.
async fn judged(
    scope: &ScopeHandle,
    reference: &reference::Agent,
    who: Who,
    civilization: &Arc<Civilization>,
    arrival: &mut Arrival,
) -> Result<(agents::Agent, Creator, Option<Document>), Refused> {
    let failed = |error: store::Error| Refused::Error(reply::failure(&error));
    let mut conn = civilization.store.acquire().await.map_err(failed)?;
    let Some(standing) = Standing::of(&mut conn, who).await.map_err(failed)? else {
        return Err(Refused::Forbidden);
    };
    if !judge::agents::holds(&standing, Over::Message) {
        return Err(Refused::Forbidden);
    }
    // Rules 1 and 2.
    let agent = {
        let _reading = civilization.live.arrivals.reading().await;
        let Some(agent) = agents::by_reference(&mut conn, reference, false).await.map_err(failed)? else {
            return Err(Refused::Error(reply::failure(&"the agent named is none the civilization has")));
        };
        arrival.resolved(Target::Agent(agent.id)).await;
        agent
    };
    let document = match agents_templates::by_id(&mut conn, &agent.template, false).await.map_err(failed)? {
        Some(record) => image_info::by_digest(&mut conn, &record.template.image.digest).await.map_err(failed)?,
        None => None,
    };
    drop(conn);
    if !judge::agents::over(&standing, Over::Message, &agent, state(civilization, agent.id).await) {
        return Err(Refused::Forbidden);
    }
    scope.allowed().await;
    Ok((agent, standing.creator.clone(), document))
}

/// The `image` error for an agent whose template is gone, or whose
/// image has no document on record: what either kind is answered
/// before its document is read.
fn undocumented(agent: &agents::Agent) -> Error {
    reply::image(&format!("the agent's template `{}` is gone, or its image has no document on record", agent.template))
}
