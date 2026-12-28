// Making a request of others.

import { z } from "zod";
import { ContentBlockSchema } from "../../../../../../shared/mcp/rmcp.js";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { To } from "./to.js";

/** Make a request of others, and wait for the one answer it gets. */
export const Frame = z.object({
  /** The request: content blocks, as MCP writes them and as a chat message carries them. The civilization reads none of it, and every party it is made of lists it as it is. */
  request: z.array(ContentBlockSchema),
  /** Whether the request takes an answer. `true`: any party it is made of may answer it, and the first answer the civilization takes ends it. `false`: no answer to it is taken, and it stands until the caller takes it back or the caller's scope ends. Every create states it: there is no default. */
  respondable: z.boolean(),
  /** Whom it is made of: see `To`. */
  to: To,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 166;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
