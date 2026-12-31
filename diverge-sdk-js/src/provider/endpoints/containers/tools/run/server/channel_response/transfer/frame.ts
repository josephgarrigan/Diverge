// The file landed in the other container, or it did not.
//
// A payload leads with one byte saying which — `0` for
// `transferred`, carrying nothing, `1` for `error`, the error's
// JSON. A `transferred`, then a finish: the file is at the
// destination; an `error`, then a finish: it is not, and nothing
// partial is.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";


export const Frame = z.union([
  z.strictObject({ transferred: z.null() }),
  /** A failure: the provider's word, as JSON. Tag `1`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const TRANSFERRED = 0;
const ERROR = 1;

/** The tag, then the variant's own bytes, or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  return "error" in frame ? tagged(ERROR, json(Error, frame.error)) : tagged(TRANSFERRED, new Uint8Array(0));
}

/** The frame out of its payload: an empty one, a tag that is neither, or a body that does not read is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  try {
    switch (tag) {
      case TRANSFERRED:
        return { transferred: null };
      case ERROR:
        return { error: Error.parse(valueOf(rest)) };
    }
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
  throw new DecodeError("unexpected_tag", tag);
}
