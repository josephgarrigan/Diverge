// The one channel a client opens on a login scope: the cancel.

import { scope, type Cancels } from "../../../../../../wire/cancel.js";

/**
 * What a client asks the civilization for while a login is open: one thing,
 * `cancel`, tag `0`, carrying nothing. It needs no room and the civilization acts on it where it arrives,
 * answering its channel with a bare finish and sending nothing more
 * on the scope; what follows is the scope's finish: the civilization stops polling the issuer, writes nothing,
 * and finishes the scope, and frames it had already sent precede the
 * finish, since a cancel is a request and not a recall. A cancel of
 * a login that has already finished changes nothing.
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
