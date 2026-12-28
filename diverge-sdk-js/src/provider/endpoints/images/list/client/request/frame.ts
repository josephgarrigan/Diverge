// What a client's request frame carries for an image listing.

import { z } from "zod";
import { DecodeError } from "../../../../../../wire/decode.js";

/**
 * Ask a provider which images the caller owns in its Store there.
 *
 * A unit struct, because the question has no parameters: the answer
 * is every image the caller built, pushed or merged and has not
 * deleted. It
 * still goes on the wire, since the payload's leading byte is what
 * says which request it is: exactly one byte, the tag. Its JSON form
 * is serde's for a unit struct, `null`.
 */
export const Frame = z.null();
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests. See the table in `provider.endpoints`. */
const TAG = 14;

/** The tag, and nothing after it. */
export function encode(_frame: Frame = null): Uint8Array {
  return Uint8Array.of(TAG);
}

/** Only the tag is read: nothing is `empty`, another tag `unexpected_tag`, and what follows it is ignored. */
export function decode(bytes: Uint8Array): Frame {
  const tag = bytes[0];
  if (tag === undefined) {
    throw new DecodeError("empty");
  }
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  return null;
}
