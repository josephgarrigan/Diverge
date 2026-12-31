//! Asking an agent something: a chat message, or a structured
//! decision.
//!
//! One request, whose `type` says which of the two things an agent's
//! image may say it does in its `/.diverge/DIVERGE.md`:
//!
//! - `chat` hands the agent a message — MCP content blocks — which
//!   joins its conversation.
//! - `structured_decisions` hands it a prompt and typed questions,
//!   which it answers with numbers.
//!
//! Both go to the agent in one order, whichever kind each is: see
//! [the order](#the-order). They never share a run: a chat message
//! joins a chat run that is open, a structured decision joins an open
//! run that a decision started — where the agent answers several at
//! once if it can — and each waits for a run of the other kind to end
//! — see [`enqueue`](crate::shared::containers::enqueue).
//!
//! # A message is what makes an agent active
//!
//! The rules:
//!
//! 1. **A message deploys the agent** if its container is down, and
//!    with it every tool the agent is served: the tools its template
//!    lists and the tools attached to it, of either scope, lazy
//!    or eager. All are started together
//!    and all are waited for.
//! 2. **A tool that cannot be deployed fails the message.** The
//!    agent's start fails, naming the tool, and every message waiting
//!    on it is answered with that error.
//! 3. **A message for an agent that is up already** first brings
//!    back any tool it is served that has gone down since; one that
//!    cannot be brought back fails the message, and nothing is
//!    delivered. No loop begins with a tool the agent is served down.
//! 4. **The agent holds its tools** from its start, while a
//!    message is on its way into it, and while it is active: a tool
//!    it is served is not undeployed for want of use meanwhile.
//! 5. **Active is the loop.** The agent is active while a loop runs
//!    in it — which only a message starts — or an MCP exchange its
//!    own container asked for is in flight, and at no other time.
//!
//! Unwatched, the request is one question and one answer, open until
//! the fate is known: the agent's program has it, or it failed.
//! Watched, the answer is the part of the agent's log that is the
//! request's: the request as the agent echoed it, and everything the
//! log took after, to the end of that run — see the
//! [response](server::response::Frame). The civilization enqueues each
//! request on the provider's wire under a key of its own minting, and
//! nothing takes one back once sent.
//!
//! # The order
//!
//! An agent takes what it is asked in the order the civilization received
//! the requests. The rules:
//!
//! 1. **Per agent.** The order is each agent's own. Nothing is said
//!    of two requests for two agents, and a request never waits on
//!    one for another agent.
//! 2. **By arrival.** A request's place is taken as the civilization reads
//!    it, off whatever connection it came on: a client's socket or a
//!    container's own connection.
//! 3. **Whoever sent it.** Two senders' requests for one agent are
//!    taken in the order they arrived, as one sender's are, but for
//!    one: while a sender's authorizer is asked about a request, that
//!    sender's later ones wait for it, and nobody else's do. Two
//!    requests one sender puts on one connection arrive in the order
//!    it sent them. On two connections they arrive in whichever
//!    order the network brings them: a sender that needs an order
//!    across connections waits for each answer before it sends the
//!    next.
//! 4. **However it is named.** A request naming the agent by its
//!    name and one naming it by its template and index are one
//!    agent's, in one order.
//! 5. **A request refused takes no place.** One that is unauthorized,
//!    names no agent, or is refused for its content holds nothing
//!    back.
//! 6. **A relayed request keeps its sender's order.** One sender's
//!    requests for an agent, relayed along one route, are taken in the
//!    order the first civilization read them, off whatever connections
//!    they came on, however many civilizations are between. Between two
//!    senders, or two routes, the order is the one they arrive in where
//!    the agent is.
//! 7. **A name that changes hands.** A request written with a name
//!    the agent was given only after a later request for it had been
//!    looked up is not ordered against that later one. Template and
//!    index never change, and are always ordered.
//!
//! Split by who SENDS, as everywhere else. A client asks — so the
//! question and the cancel are in [`client`] — and the civilization answers,
//! so the answer is in [`server`].

pub mod client;
pub mod server;
