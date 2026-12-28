// The channels a client opens on a connection: the close, and bytes
// for the database.

import { scope, type Cancels } from "../../../../../../../wire/cancel.js";
import { DecodeError, splitTag } from "../../../../../../../wire/decode.js";

/**
 * One channel on a connection: one byte of tag, then nothing for
 * `close`, tag `0`, which ends the session, and the bytes as they are
 * for `bytes`, tag `1`: these bytes of the frontend protocol, for the
 * database. The rules:
 *
 * 1. `close` ends the session: it is the scope's cancel (see
 *    `wire/cancel.ts`), which the civilization answers with the channel's
 *    bare finish, and then the scope's.
 * 2. `bytes` is answered by the channel's finish, and nothing before
 *    it, once the civilization has taken the bytes toward the database. A
 *    client sends its next `bytes` once the last is finished, which
 *    is what keeps them in order; where the bytes are cut is the
 *    client's to choose, and means nothing.
 * 3. A channel opened after the session ended is answered by its
 *    finish and does nothing.
 */
export type Frame = "close" | { readonly bytes: Uint8Array };

/** Tag for `close`. */
const CLOSE = 0;
/** Tag for `bytes`. */
const BYTES = 1;

/** The tag, then the bytes for `bytes`. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "close") {
    return Uint8Array.of(CLOSE);
  }
  const payload = new Uint8Array(1 + frame.bytes.length);
  payload[0] = BYTES;
  payload.set(frame.bytes, 1);
  return payload;
}

/** A channel request out of its payload; a tag that names no variant is the `unexpected_tag` error. */
export function decode(payload: Uint8Array): Frame {
  const [tag, rest] = splitTag(payload);
  switch (tag) {
    case CLOSE:
      return "close";
    case BYTES:
      return { bytes: rest };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}

/**
 * What the request says of cancels (see `wire/cancel.ts`): `close`
 * ends its scope, and none of its channels is cancelled apart from it.
 */
export const CANCELS: Cancels = scope(CLOSE);
