// A piece of the file being written, or the news that there will not
// be one.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";

/**
 * A piece of the file being written, or the news that there will not
 * be one. A payload leads with one byte saying which — `0` for
 * `body`, `1` for `error` — and the rest is that variant's own
 * bytes: the piece verbatim, or the error's JSON.
 *
 * | the channel ends with | means |
 * |-----------------------|-------|
 * | bodies, then a finish | that was the whole content |
 * | an `error`, then a finish | the full content was not streamed |
 *
 * Only a finish ends it. The `body` is what a piece of a file is
 * anywhere (`shared.containers.write_bytes`); the `error` beside it
 * is the exchange's own: the caller cannot supply the content it was
 * asked for.
 */
export const Frame = z.union([
  /** A piece of the file. Tag `0`. */
  z.strictObject({ body: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** A failure. Tag `1`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const BODY = 0;
const ERROR = 1;

/** The tag, then the piece verbatim or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  return "body" in frame ? tagged(BODY, frame.body) : tagged(ERROR, json(Error, frame.error));
}

/** The frame out of its payload: an empty one, a tag that is neither, or an error that does not parse is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BODY:
      return { body: content(rest) };
    case ERROR:
      try {
        return { error: Error.parse(valueOf(rest)) };
      } catch (cause) {
        throw new DecodeError("body", undefined, cause);
      }
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
