// Agents, and their templates.
//
// An agent is made from a template under a name, lives as a record the
// civilization keeps, and runs as a container on a provider from its
// first message. Its log is the civilization's; its container's files are
// reached through download, upload, transfer and a filetree watch. `rename`
// changes one's name; `attach` gives one a tool, which its record lists
// from then on, and `detach` takes tools off. The MCP servers an
// agent calls are `tools`: those its program declares at its
// registration, and those its record lists.

export * as create from "./create/index.js";
export * as get from "./get/index.js";
export * as delete from "./delete/index.js";
export * as message from "./message/index.js";
export * as list from "./list/index.js";
export * as rename from "./rename/index.js";
export * as attach from "./attach/index.js";
export * as detach from "./detach/index.js";
export * as tag from "./tag/index.js";
export * as untag from "./untag/index.js";
export * as download from "./download/index.js";
export * as upload from "./upload/index.js";
export * as transfer from "./transfer/index.js";
export * as exec from "./exec/index.js";
export * as connect from "./connect/index.js";
export * as terminal from "./terminal/index.js";
export * as filetree from "./filetree/index.js";
export * as templates from "./templates/index.js";
export * as memory_usage from "./memory_usage/index.js";
export * as disk_usage from "./disk_usage/index.js";
