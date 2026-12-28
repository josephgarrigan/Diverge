// The one channel a client opens on a transfer: the cancel.

import { scope, type Cancels } from "../../../../../../wire/cancel.js";

/**
 * What a client asks the civilization for while a transfer runs: one thing,
 * `cancel`, tag `0`, carrying nothing: the scope's cancel. It needs no
 * room, and the civilization acts on it where it arrives: it stops reading the source and writing the destination; what had already landed stays,
 * answers this channel with a bare finish, and sends nothing more on
 * the scope but its finish. A client that lets go of the stream before
 * its finish sends it by itself.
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
