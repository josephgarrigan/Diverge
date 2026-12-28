// The frame-level client: the half that mints scopes and channels.
//
// One socket, its handshake first — the connection's, not this
// half's (`../handshake/`), with this end its connector — then split
// in two: `router.Router` is the read loop — frames off the socket,
// forwarded WHOLE to whoever registered for them — and
// `SocketHandle` is the write half and what a caller keeps hold of.
// `dial.dial` makes both. `handle.Handle` is what every endpoint
// takes: the four sends, which the proxy half implements too, so that
// nothing above this line knows which it holds.
//
// `traffic` is what a connection has carried, as its handle counts
// it: the frames and the bytes each way, and the scopes open on it —
// what whoever keeps several connections to one peer chooses among
// them by, and knows an unused one by.
//
// Every queue here holds one frame ahead of its reader, which paces
// the far end (`../credit.ts`). The obligation on a caller is
// therefore sharp: read what you asked for, or let go of it, which
// sends its cancel where it has one (`../cancel.ts`).
//
// The Rust's modules are modules here — `channel`, `dial`, `handle`,
// `router`, `scope`, `traffic` — and what each holds is named flat
// beside them too, where this package's endpoints have always reached
// for it; `dial` alone is the module only, since the module and its
// function cannot share the name. The Rust's `registration` is the
// `Registry`: in one thread, the map both halves share is the queue
// the Rust sends registrations over.

export * as channel from "./channel.js";
export * as dial from "./dial.js";
export * as handle from "./handle.js";
export * as router from "./router.js";
export * as scope from "./scope.js";
export * as traffic from "./traffic.js";
export * from "./handle.js";
export * from "./scope.js";
export * from "./channel.js";
export * from "./receiver.js";
export * from "./window.js";
export * from "./registry.js";
export * from "./router.js";
export * from "./socket_handle.js";
export * from "./traffic.js";
export * from "./authenticator.js";
export * from "./authorize.js";
export * as transcript from "./transcript.js";
export * from "./handshake_error.js";
export { DialError, url, type DialErrorKind } from "./dial.js";
export * from "./error.js";
