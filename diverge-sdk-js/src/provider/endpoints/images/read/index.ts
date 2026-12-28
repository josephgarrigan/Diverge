// A provider's read scope: whether it can supply one image, and, where
// it can, everything read of it — a manifest by digest, a blob by
// digest, the proof, its DIVERGE.md and its icons — each on a channel
// the caller opens, and the cancel that ends the scope. The civilization's
// own `images.read` shares the channels and the held scope's handle.

export * as client from "./client/index.js";
export * as server from "./server/index.js";
