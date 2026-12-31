// A piece of the file, or the news that there will not be one.
//
// A payload leads with one byte saying which — `0` for `body`, `1`
// for `error` — and the rest is the piece verbatim, or the error's
// JSON. Bodies, then a finish: the bytes are the file; an `error`,
// then a finish: the file was not read, or not all of it.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";


export const Frame = z.union([
  z.strictObject({ body: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** A failure: the provider's word, as JSON. Tag `1`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const BODY = 0;
const ERROR = 1;

/** The tag, then the variant's own bytes, or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  return "error" in frame ? tagged(ERROR, json(Error, frame.error)) : tagged(BODY, frame.body);
}

/** The frame out of its payload: an empty one, a tag that is neither, or a body that does not read is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  try {
    switch (tag) {
      case BODY:
        return { body: content(rest) };
      case ERROR:
        return { error: Error.parse(valueOf(rest)) };
    }
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
  throw new DecodeError("unexpected_tag", tag);
}
