// An agent template: what an agent is made from, held by its hash.
//
// A template is everything about an agent that is the same for every
// one made from it and that its image does not say of itself: the
// image, what a container of it is given beyond what the image needs,
// the arguments, and, where the template names them, the provider it
// runs on with the volumes it mounts there and its FUSE mounts. The
// shape is `template`, written once here and typed by what it is for:
// its `type`, the first member, is `"agent"` for an agent template. A
// tool template is another shape, the
// `shared.containers.dependencies.Template` an agent's program
// declares, which carries no `type`: the two kinds never hash the
// same, and each family makes, lists and deletes its own. The id is
// the template's hash: the SHA-256 of its canonical bytes over
// `hashed`.

export * from "./template.js";
