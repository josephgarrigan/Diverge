// The one channel a client opens on an exec: the cancel.

import { scope, type Cancels } from "../../../../../../wire/cancel.js";

/**
 * What a client asks the civilization for while an exec runs: one thing,
 * `cancel`, tag `0`, carrying nothing, which kills the command; the
 * scope's finish answers it.
 */
export type Frame = "cancel";

/** Tag for `cancel`. */
const CANCEL = 0;

/** One byte, laid out by hand. */
export function encode(_frame: Frame): Uint8Array {
  return Uint8Array.of(CANCEL);
}

/**
 * What the request says of cancels (see `wire/cancel.ts`): `cancel`
 * ends its scope, and none of its channels is cancelled apart from it.
 */
export const CANCELS: Cancels = scope(CANCEL);
