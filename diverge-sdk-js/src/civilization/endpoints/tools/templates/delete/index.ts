// Deleting a tool template.
//
// One request, one answer. A client names a template of its own by
// its id; the civilization answers that the template is deleted, that no
// template has that id, that a tool is made from it or an agent template
// lists it and it was left as it is, or that it failed, and the scope finishes. The template's
// `template` compartment of the database goes with it, every table in
// it, and by nothing else.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
