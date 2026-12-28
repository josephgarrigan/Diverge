// The one channel a client opens on a create: the cancel.

import { scope, type Cancels } from "../../../../../../wire/cancel.js";

/**
 * What a client asks the civilization for while its request is pending: one
 * thing, `cancel`, tag `0`, carrying nothing. Nothing comes back on
 * this channel; what comes back is the scope's finish: the request is
 * removed from every list it was in, and the scope finishes
 * with no answer. A cancel that arrives after an answer was taken
 * changes nothing: the answer precedes the finish.
 */
export type Frame = "cancel";

/** Tag for `cancel`. */
const CANCEL = 0;

/** One byte, laid out by hand: one tag is not a shape a format would help with. */
export function encode(_frame: Frame): Uint8Array {
  return Uint8Array.of(CANCEL);
}

/**
 * What the request says of cancels (see `wire/cancel.ts`): `cancel`
 * ends its scope, and none of its channels is cancelled apart from it.
 */
export const CANCELS: Cancels = scope(CANCEL);
