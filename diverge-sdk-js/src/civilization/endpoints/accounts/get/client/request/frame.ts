// Getting one account, by its identity.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Reference } from "../../../../../../civilization/endpoints/accounts/reference.js";

/** Ask the civilization for one account, by its identity. */
export const Frame = z.object({
  /** The account. */
  account: Reference,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 46;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
