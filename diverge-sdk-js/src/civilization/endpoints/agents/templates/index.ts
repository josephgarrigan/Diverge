// Agent templates: what an agent is made from, kept under the hash
// of itself. A template lists no tools: the tools an agent has are
// its own record's and its program's — see `tools`.

export * from "./agent_type.js";
export * from "./template.js";
export * from "./shown.js";
export * as create from "./create/index.js";
export * as get from "./get/index.js";
export * as list from "./list/index.js";
export * as delete from "./delete/index.js";
export * as tag from "./tag/index.js";
export * as untag from "./untag/index.js";
