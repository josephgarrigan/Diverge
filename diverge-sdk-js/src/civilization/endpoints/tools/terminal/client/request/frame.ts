// Opening a terminal in a tool's container.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../civilization/reference/tool.js";
import { Open } from "../../../../../../shared/containers/terminal/open/open.js";

/**
 * Open a terminal in a tool's container: the tool, then the size's
 * own members — `cols`, `rows` — as
 * `shared.containers.terminal.open.Open` states them.
 */
export const Frame = z.object({
  /** Whose container. */
  tool: Tool,
  ...Open.shape,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 120;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
