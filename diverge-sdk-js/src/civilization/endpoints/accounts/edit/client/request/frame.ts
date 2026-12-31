// Changing an account: a patch to its description and its authorizer.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Reference } from "../../../../../../civilization/endpoints/accounts/reference.js";
import { Patch } from "../../../../../../civilization/patch/operation.js";

/**
 * Ask the civilization to change an account: a patch to its editable
 * members. The patch is applied to the account's `Editable`
 * document, whole or not at all, and the result is the account from
 * then on. The identity is not editable: another identity is another
 * account.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The account to change. */
  account: Reference,
  /** The patch, applied to the `Editable` document. Empty, nothing changes. */
  patch: Patch,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 49;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
