// What a server's channel response frame carries on a write channel.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";

/**
 * The file is at the path, or the news that it is not.
 *
 * A payload leads with one byte saying which — `0` for `written`, `1`
 * for `error` — and the rest is that variant's own bytes: nothing
 * (`shared.containers.write_path.response.Frame`, which means the same thing wherever the exchange
 * happens), or the error's JSON, the exchange's own.
 *
 * | the channel ends with | means |
 * |-----------------------|-------|
 * | a `written`, then a finish | the file is at the path |
 * | an `error`, then a finish | the file is not, and the path is as it was |
 */
export const Frame = z.union([
  /** Done. Tag `0`. */
  z.strictObject({ written: z.null() }),
  /** A failure. Tag `1`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const WRITTEN = 0;
const ERROR = 1;

/** The tag alone, or the tag and the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  return "error" in frame ? tagged(ERROR, json(Error, frame.error)) : tagged(WRITTEN);
}

/** The frame out of its payload; a tag that names neither is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case WRITTEN:
      return { written: null };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
