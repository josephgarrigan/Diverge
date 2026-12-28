// Capacity: asking a provider how much the caller may still use.
//
// One question, one answer: a client asks, a provider says three numbers of
// bytes — the room in the Store, the memory and the overlay disk a container
// run could still reserve — and the scope finishes. Split by who SENDS: the
// question is in `client`, the answer in `server`.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
