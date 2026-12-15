// Connecting to a tool.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../daemon/reference/tool.js";

/**
 * Ask the daemon to serve a tool: start its container if it does not
 * run, hold it, and answer the tool's MCP exchanges on this scope.
 * The tool is named by its template and its owner, as `reference`
 * states. Another daemon's tool is not served on, and a connect makes
 * no tool: either is `not_found`. While the scope is open the tool is
 * held by it exactly as by an active agent that has it. Any requester
 * the grants reach may open one: an account, an agent's container or
 * a tool's.
 * Every exchange is stamped with the `Caller` as the daemon attests
 * whoever opened the scope: an account as a `client`, an agent's
 * container as the `agent` it is, a tool's container as a `tool`. A
 * client's and a tool's scope is one MCP session in the tool, closed
 * when the scope ends; an agent's is the session its own calls into
 * the tool ride, which the scope's end does not close.
 */
export const Frame = z.object({
  /** The tool: its template, by id, and whose it is. See `reference.Tool`. */
  tool: Tool,
  /** Served by another daemon: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 81;

/** The payload: the tag, then the frame as JSON, as every request of the daemon's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
