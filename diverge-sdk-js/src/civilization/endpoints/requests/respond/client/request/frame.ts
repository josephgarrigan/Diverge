// Answering a request made of the caller.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { ContentBlockSchema } from "../../../../../../shared/mcp/rmcp.js";
import { Relay } from "../../../../../../shared/relay.js";
import { RequestId } from "../../../id.js";

/** Answer one request made of the caller, by its id. */
export const Frame = z.object({
  /** Which request, by its id: as a list, or its creator, names it. */
  id: RequestId,
  /** The answer: content blocks, as MCP writes them. The civilization reads none of it, and the creator is sent it as it is. */
  response: z.array(ContentBlockSchema),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 15;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
