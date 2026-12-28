// Watching a tool's container whole.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../civilization/reference/tool.js";

/**
 * Ask the civilization for a tool's container's tree, and every change to it
 * for as long as the scope is open: the container's whole filesystem. There is
 * no path to narrow it, since a watch is of the whole container. A tool whose
 * container is not running is deployed for it, and held up meanwhile.
 */
export const Frame = z.object({
  /** The tool: its template by id, and whose it is. */
  tool: Tool,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 94;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
