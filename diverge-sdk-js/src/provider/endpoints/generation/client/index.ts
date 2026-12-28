// The client side of a generation request: what a client sends — the
// `Generation` the connection is in from now on — and `execute`,
// which performs the exchange: hand it a `Handle` and the request,
// and it says whether the generation was taken.

export * as request from "./request/index.js";
export * from "./execute.js";
