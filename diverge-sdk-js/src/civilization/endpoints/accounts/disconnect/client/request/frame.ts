// Closing every connection a client has as an account.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Reference } from "../../../../../../civilization/endpoints/accounts/reference.js";

/**
 * Ask the civilization to close every connection a client has as an account,
 * by its identity. Every connection made as it is
 * closed, whoever dialled it: a client's, and another civilization's that
 * reaches this one as it. The civilization answers without waiting for them
 * to end, so an account may disconnect itself; nothing else changes.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The account. */
  account: Reference,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 135;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
