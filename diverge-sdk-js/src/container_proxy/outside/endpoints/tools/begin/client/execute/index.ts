// Performing a begin on a tool container, rather than describing it.
//
// `execute` opens the scope, waits for `begun`, and hands back four
// things: an `ExecuteHandle`, through which the server opens the five
// MCP exchanges and answers the proxy's channels; the `Asks` the proxy
// opens on the scope, to relay; the `Events`, which are the main
// stream after `begun` — the proxy's word whenever the container goes
// active and inactive, and how its end is heard and told apart from
// the connection dying; and what the program is, a
// `Registered`.

export * from "./error.js";
export * from "./events.js";
export * from "./execute.js";
export * from "./execute_handle.js";
