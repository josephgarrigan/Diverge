// Listing accounts, narrowed, and keeping the list.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Filter } from "./filter.js";

/**
 * Ask the civilization for the accounts, narrowed. Everything is optional,
 * and a request with none of it — `{}` on the wire — is every
 * account there is. The members but `count` are
 * the filter, flattened in.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  ...Filter.shape,
  /** How many accounts the list is kept to: the first that many that match are the list, one leaving that window removed as one entering it is added. `0` is a list of nothing. Absent, no cap. */
  count: z.number().int().nonnegative().optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 47;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
