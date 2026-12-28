// The Diverge SDK: one package for everything that crosses a Diverge
// wire, module for module the mirror of `diverge-sdk-rs`.
//
// `wire` is what every protocol is spoken over — the frames, the
// encodings, the client half that mints scopes and channels, and the
// proxy half that asks a Tauri app's Rust to do so. `shared` is the
// shapes more than one endpoint is made of. `civilization` is the civilization
// protocol: its exchange shapes and its endpoints. `provider` is the
// provider protocol, every endpoint of it, and `container_proxy` the
// proxy's: `outside`, every scope a provider opens into a container's
// proxy, and `inside`, what a program beside the proxy uses. What
// only a Node host has — identities, file locks, the wire's listening
// half — is `@diverge/sdk/node` (`src/node.ts`).

export * as wire from "./wire/index.js";
export * as shared from "./shared/index.js";
export * as civilization from "./civilization/index.js";
export * as provider from "./provider/index.js";
export * as container_proxy from "./container_proxy/index.js";
export * as postgres_supervisor from "./postgres_supervisor/index.js";

/**
 * The most bytes one frame of content carries, anywhere in this
 * package — a container file read out or written in, a transfer's
 * chunk. The SENDER's rule alone: content larger than this leaves as
 * adjacent frames, and every receiver is chunk-naive — same content,
 * next frame, append — and never measures.
 */
export const CHUNK_SIZE = 64 * 1024;

/**
 * How many frames a sender may have on one stream that its reader's
 * consumer has not yet taken: the room every stream opens with — see
 * `wire/credit.ts`, where it is defined. With `CHUNK_SIZE` it bounds
 * what one stream may have in flight, `AHEAD × CHUNK_SIZE`.
 */
export { AHEAD } from "./wire/credit.js";
