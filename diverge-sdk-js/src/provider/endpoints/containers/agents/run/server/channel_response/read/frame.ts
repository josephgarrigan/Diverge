// What a server's channel response frame carries on a read channel.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";

/**
 * A piece of the file, or the news that there will not be one.
 *
 * A payload leads with one byte saying which — `0` for `body`, `1`
 * for `error` — and the rest is that variant's own bytes: the piece,
 * verbatim (`shared.containers.read.response.Frame`, which means the
 * same thing wherever the exchange happens), or the error's JSON, the
 * exchange's own.
 *
 * | the channel ends with | means |
 * |-----------------------|-------|
 * | bodies, then a finish | the bytes are the file |
 * | an `error`, then a finish | the file was not read, or not all of it |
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

/** The tag, then the piece or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  return "body" in frame ? tagged(BODY, frame.body) : tagged(ERROR, json(Error, frame.error));
}

/** The frame out of its payload; a tag that names neither is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BODY:
      return { body: content(rest) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
