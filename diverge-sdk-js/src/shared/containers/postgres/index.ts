// A database connection the container opened, carried to the caller.
//
// The provider carries every such connection out as a PAIR of
// channels, one per direction, correlated by the id each carries: the
// opening half carries a `request.Connect`, the id and the scope the
// container's driver chose by the port it dialed — one of its three
// scopes, and the database lives with the caller; the other half
// quotes the id alone, a `request.Postgres`. The provider's channel
// carries what the DATABASE says, its
// finish the database connection closed (an empty finish the caller
// declining to dial); the caller's carries what the CONTAINER wrote,
// its finish the container's socket ended — both as `response.Frame`s.
// Two channels because only a responder can end a channel. A pool is a
// pair per connection, in parallel; nothing is parsed.

export * as request from "./request/index.js";
export * as response from "./response/index.js";
