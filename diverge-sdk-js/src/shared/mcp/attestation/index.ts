// Who a request came from, and who a response came from, as the
// civilization stamps them into `_meta`: a `Caller` on a request, a `Tool`
// on a response. A reader takes the one it expects with `request` or
// `response`, and an `AttestationError` is a `_meta` without one or
// with one that is not that.

export * from "./agent.js";
export * from "./attested.js";
export * from "./caller.js";
export * from "./tool.js";
export * from "./error.js";
export * from "./request.js";
export * from "./response.js";
/** The Rust's name for the error: `AttestationError`, by the name the Rust module gives it. */
export { AttestationError as Error } from "./error.js";
