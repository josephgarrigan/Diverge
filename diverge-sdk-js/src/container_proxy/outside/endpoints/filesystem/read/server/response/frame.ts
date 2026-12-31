// What a server's response frame carries for a read.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A piece of the file, or the news that there will not be one. A
 * payload leads with one byte saying which — `0` `body`, `1` `error`
 * — and the rest is that variant's own bytes: the piece as it is, or
 * the error's JSON.
 *
 * | the scope ends with | means |
 * |---------------------|-------|
 * | bodies, then a finish | the bytes are the file |
 * | an `error`, then a finish | the file was not read, or not all of it |
 *
 * Only a finish ends it. A zero-byte file is one empty body, then the
 * finish, so that a finish with nothing before it keeps its standing
 * meaning: could not serve, with nothing to say. Each body is at most
 * `CHUNK_SIZE`, in order, and every one appends to the file — a
 * `shared.containers.read` response frame, which means the same thing
 * wherever the exchange happens; the `error` beside it is the
 * exchange's own.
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

/** A frame out of its payload; the body is a view of `bytes`, not a copy. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BODY:
      return { body: content(rest) };
    case ERROR: {
      const parsed = Error.safeParse(valueOf(rest));
      if (!parsed.success) {
        throw new DecodeError("body", undefined, parsed.error);
      }
      return { error: parsed.data };
    }
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
