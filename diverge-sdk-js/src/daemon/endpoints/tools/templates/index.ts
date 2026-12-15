// Tool templates: what a tool is made from, held by its hash.
//
// A template is a `Template`: everything about a tool that its image
// does not say of itself — the image, what is added to its limits,
// the arguments, the provider it runs on with the volumes it mounts,
// the files and directories served into it, an agent's among them,
// and what it exposes. What the image says — its `Mode`, lazy or
// eager, and its `Scope`, one tool per agent or one for all — is no
// member of it. The id is the hash of the template's canonical bytes,
// so the same template made twice is one template.
//
// A template is made two ways, and is the same template either way: a
// caller's `create`, or an agent's program declaring it at its
// registration, which makes it where the daemon has none. Nothing but
// a `delete` removes one, however it was made. `get` answers one by
// id; `list` lists them, narrowed; `delete` removes one no tool is
// made from, and its `template` compartment of the database with it,
// which nothing else removes; `tag` and `untag` change a template's
// tags, which are the caller's and not in the template's hash.
//
// A tool is made from a template by an agent having it, and by no
// request: see `tools`. An agent template and a tool template are two
// namespaces: each family lists and deletes its own.

export * from "./shown.js";
export { Template } from "../../../../shared/containers/dependencies/template.js";
export * as create from "./create/index.js";
export * as delete from "./delete/index.js";
export * as get from "./get/index.js";
export * as list from "./list/index.js";
export * as tag from "./tag/index.js";
export * as untag from "./untag/index.js";
