// Events: the graph of who sent to whom through the daemon.
//
// An EVENT is one edge of that graph: a sender and a receiver, each a
// `Party` — an account over an endpoint, an agent or a tool — named
// by what never changes and never by its name; a tool another daemon
// runs, which an agent lists, is no party, and stands as the party
// that first listed it. One event per sender and
// receiver, with a `count` that grows; an edge is removed when either
// of its parties is deleted, and at no other time. What passed is not
// said: the receiver's kind implies it, a message for an agent and a
// call or a read for a tool. `list` is the one request.

export * from "./event.js";
export * from "./party.js";
export * as list from "./list/index.js";
