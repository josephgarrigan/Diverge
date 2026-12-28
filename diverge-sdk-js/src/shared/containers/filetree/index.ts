// Watching a container's filesystem.
//
// The caller opens a channel that carries nothing — the channel is the
// ask — and the provider answers with a filetree stream over the
// container's root: one snapshot, then one frame per change, for as
// long as the channel lives.

export * as response from "../../filetree/response/index.js";
