// Tool templates: what a tool is made from, held by its hash.
//
// A template is a `Template`: everything about a tool that its image does not
// say of itself — the image, what is added to its limits, the arguments, and
// what it exposes. What the image says — its `Mode`, lazy or eager, and its
// `Scope`, one tool per agent or one for all — is no member of it. The id is
// the hash of the template's canonical bytes, so the same template made twice
// is one template.
//
// `create` makes one, and nothing else does. `get` answers one by
// id; `list` lists them, narrowed; `delete` removes one no tool is
// made from and no agent template lists, and its `template` compartment of the database with it,
// which nothing else removes; `tag` and `untag` change a template's
// tags, which are the caller's and not in the template's hash.
//
// A tool is made from a template by an agent having it, and by no
// request: see `tools`. An agent template and a tool template are two
// namespaces: each family lists and deletes its own.

export * from "./shown.js";
export * from "./template.js";
export * as create from "./create/index.js";
export * as delete from "./delete/index.js";
export * as get from "./get/index.js";
export * as list from "./list/index.js";
export * as tag from "./tag/index.js";
export * as untag from "./untag/index.js";
