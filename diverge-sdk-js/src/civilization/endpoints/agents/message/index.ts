// Asking an agent something: a chat message, or a structured
// decision, by the request's `type`. Both go to the agent in one
// order, whichever kind each is: see "The order". Unwatched, the
// answer is the request's fate; watched, it is what the agent's log
// takes of it.
//
// A message is what makes an agent active. It deploys the agent if
// its container is down, and with it every tool the agent is served —
// the tools its template lists and the tools attached to it, of
// either scope, lazy or eager — all started together and all waited
// for; a tool that cannot be deployed fails the start, naming the
// tool, and the message with it. A message for an agent that is up already
// first brings back any tool it is served that has gone down; one
// that cannot be brought back fails the message, and nothing is
// delivered. The agent holds its tools from its start, while a
// message is on its way into it, and while it is active.
//
// # The order
//
// An agent takes what it is asked in the order the civilization received
// the requests. The rules:
//
// 1. **Per agent.** The order is each agent's own. Nothing is said
//    of two requests for two agents, and a request never waits on
//    one for another agent.
// 2. **By arrival.** A request's place is taken as the civilization reads
//    it, off whatever connection it came on: a client's socket, or a
//    container's own connection.
// 3. **Whoever sent it.** Two senders' requests for one agent are
//    taken in the order they arrived, as one sender's are, but for
//    one: while a sender's authorizer is asked about a request, that
//    sender's later ones wait for it, and nobody else's do. Two
//    requests one sender puts on one connection arrive in the order
//    it sent them. On two connections they arrive in whichever
//    order the network brings them: a sender that needs an order
//    across connections waits for each answer before it sends the
//    next.
// 4. **However it is named.** A request naming the agent by its
//    name and one naming it by its template and index are one
//    agent's, in one order.
// 5. **A request refused takes no place.** One that is unauthorized,
//    names no agent, or is refused for its content holds nothing
//    back.
// 6. **A relayed request keeps its sender's order.** One sender's
//    requests for an agent, relayed along one route, are taken in the
//    order the first civilization read them, off whatever connections
//    they came on, however many civilizations are between. Between two
//    senders, or two routes, the order is the one they arrive in where
//    the agent is.
// 7. **A name that changes hands.** A request written with a name
//    the agent was given only after a later request for it had been
//    looked up is not ordered against that later one. Template and
//    index never change, and are always ordered.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
