// The server side of a generation request: what a provider sends.
// `response` is the whole of it: a provider answers whether the
// generation stated is taken, and is done; it
// opens no channel.

export * as response from "./response/index.js";
