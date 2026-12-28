// Running an agent container: the request, the channels either side
// opens on the scope, what the provider streams back — the agentic
// loop's chunks, which the civilization logs and a client reads out of
// `agents.logs` — and the executor that holds the run.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
