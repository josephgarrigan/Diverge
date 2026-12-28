// Getting one agent template.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";

/** Ask the civilization for one agent template, by its id. */
export const Frame = z.object({
  /** The template, by its id: the hash of the template itself. */
  id: z.string(),
  /** Whether the answer carries the template's arguments. Required, `true` or `false`, and never supposed. `true`, the template in the answer has its `arguments`, and the caller holds the `arguments` action over it beside the `get`: one who does not is answered `forbidden`. `false`, the template in the answer has none, and nothing beyond the `get` is asked. */
  arguments: z.boolean(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 10;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
