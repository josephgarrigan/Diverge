// The dependencies a container declares, asked of the caller: each a
// tool container, as a template the caller deploys unread — the one
// shape a tool template has, however a tool comes to be made from it.
//
// An AGENT container's program answers its registration with the tools it
// depends on — each a `Template`: a tool container the caller runs, by its
// image — a digest, and where its bytes may be fetched — what it is given
// beyond what the image needs, and its arguments — and named by its id, the
// hash of its canonical bytes. What kind of tool it is, is not the
// declaration's to say: the image is a tool's, and its own document says how it
// is kept running, how far it is shared, and the memory and the disk it needs.
// A TOOL container has no dependencies.
//
// A `Template` is the civilization's tool template as well: a declaration
// makes the template where the civilization has none, and one a request
// makes — see `civilization.endpoints.tools.templates` — is the same
// template, by the same id.

export * from "./template.js";
