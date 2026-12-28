// The container scopes of the provider protocol: an agent's run, a tool's run,
// and the caller half both of them share — the channel readers, the main
// stream's one reader, and the answers to what the provider asks back.

export * as agents from "./agents/index.js";
export * as tools from "./tools/index.js";
export * as client from "./client/index.js";
