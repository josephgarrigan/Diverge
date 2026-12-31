// Performing a begin on an agent container, rather than describing it.
//
// `execute` opens the scope, waits for `begun`, and hands back three
// things: an `ExecuteHandle`, through which the server opens the
// family's own channels and answers the proxy's; the `Asks` the proxy
// opens on the scope, to relay; and the `Chunks`, the agent's
// conversation off the main stream.

export * from "./chunks.js";
export * from "./error.js";
export * from "./execute.js";
export * from "./execute_handle.js";
