// What a client's request frame carries for an expose run.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../wire/encode.js";

/**
 * Expose one path. One JSON object behind the tag, of exactly one
 * member, the `path`: `{"path":"chat"}`. Every request to the
 * exposure is forwarded to the connector, on the scope.
 */
export const Frame = z.object({
  /** The exposure's path: the last part of its URL, one `expose.path.valid` states. */
  path: z.string(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests; see the table in `provider.endpoints`. */
const TAG = 31;

/** The tag, then the frame as JSON. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}

/** The request out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  return Frame.parse(valueOf(rest));
}
