// The wire: what every protocol in this package is spoken over.
//
// One WebSocket, every message one BINARY frame with a nine-byte
// header — `frame`; the connection either end may hold, accepted or
// dialled — `connection`; how every stream is paced one frame ahead
// by its reader — `credit`; how what runs in a scope is stopped —
// `cancel`; how a type becomes a payload's bytes and comes back out —
// `encode`, `decode` and `postcard`; the two frame-level halves,
// `client`, which mints scopes and channels and routes what answers
// them, and `server`, which is told about scopes and answers inside
// them, each built on a connection once its `handshake` — each end's
// token, the connector's first — is done, and sealed — `seal`; and
// `proxy`, the client held through an app's native side. None of it
// names an endpoint: the civilization and the provider define their own
// request vocabularies on top of this and nothing here knows which it
// is carrying.
//
// All of it runs wherever this package does — a page, a webview, Node,
// Deno, Bun — on the platform's own `WebSocket`, Web Crypto and
// encoders. Listening for connections is the one thing it cannot do
// there; that is `@diverge/sdk/node`'s.

export * as frame from "./frame/index.js";
export * as connection from "./connection.js";
export * as credit from "./credit.js";
export * as cancel from "./cancel.js";
export * as encode from "./encode.js";
export * as decode from "./decode.js";
export * as postcard from "./postcard.js";
export * as handshake from "./handshake/index.js";
export * as seal from "./seal.js";
export * as client from "./client/index.js";
export * as server from "./server/index.js";
export * as proxy from "./proxy/index.js";
export * from "./encode.js";
export * from "./decode.js";
export { Connection, ConnectionError, type Carrier, type Carried, type ConnectionErrorKind } from "./connection.js";
