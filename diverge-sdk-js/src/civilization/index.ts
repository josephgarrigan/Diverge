// The civilization protocol.
//
// `client` holds the exchange shapes every endpoint's `execute` is
// built on; `endpoints` holds the endpoints, one folder each, in the
// tree the civilization's own module tree has. Around them the vocabulary
// every family is made of: who made a thing, `creator`; how one list
// item points at another, `key`; how a request names a record,
// `reference`; what authorizes a request,
// `authorizer`; how a record is edited,
// `patch`; what an agent is made from, `template`, and what its
// create names, `create`; where a transfer lands, `transfer`; what a
// download sends, `download`; how a program points a reader at one tab
// of one of these, `link`.

export * as client from "./client/index.js";
export * as agent_log from "./agent_log/index.js";
export * as authorizer from "./authorizer/index.js";
export * as command_log from "./command_log/index.js";
export * as create from "./create/index.js";
export * as creator from "./creator/index.js";
export * as download from "./download/index.js";
export * as expose from "./expose/index.js";
export * as endpoints from "./endpoints/index.js";
export * as key from "./key/index.js";
export * as lifecycle from "./lifecycle/index.js";
export * as link from "./link/index.js";
export * as patch from "./patch/index.js";
export * as reference from "./reference/index.js";
export * as template from "./template/index.js";
export * as time from "./time.js";
export * as tool_log from "./tool_log/index.js";
export * as transfer from "./transfer/index.js";
export * as usage from "./usage/index.js";

/**
 * The TCP port a civilization accepts the protocol on unless its own
 * configuration says otherwise: one above the port a provider
 * listens on, so that a civilization and a provider on one host do not
 * contend for it. What a client dials by default.
 */
export const DEFAULT_PORT = 14980;

/**
 * The file under a civilization's root — its configuration directory —
 * that a running civilization holds locked for its life, with its process
 * id inside: one civilization per root, a second start refused at once,
 * and the lock let go by the kernel when the holder dies. Named
 * here, beside the port, so a client that starts or stops a civilization
 * finds it where the civilization does.
 */
export const LOCK_FILE = "civilization.lock";
