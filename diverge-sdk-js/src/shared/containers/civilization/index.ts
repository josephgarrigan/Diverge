// A civilization connection the container's program opened, carried to the
// caller.
//
// The program dials its proxy on the loopback's `/civilization` and speaks
// the civilization protocol on it as a client speaks it to the civilization, and
// the provider carries every such connection out as a PAIR of
// channels, one per direction, correlated by a `request.Civilization` each
// carries, exactly as it carries a postgres connection: the
// provider's channel carries what the CIVILIZATION says, as `server.Frame`s,
// its finish the civilization closing the connection (an empty finish the
// caller declining); the caller's carries what the PROGRAM sends, as
// `client.Frame`s, its finish the program's socket ended. Two channels
// because only a responder can end a channel, and a connection has to
// be endable from both sides. No credential passes: an auth frame is
// the one frame of either side neither `Frame` has.

export * as client from "./client/index.js";
export * as request from "./request/index.js";
export * as server from "./server/index.js";
