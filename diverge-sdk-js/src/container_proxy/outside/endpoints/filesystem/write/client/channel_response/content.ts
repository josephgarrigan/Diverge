// What a client's channel response frame carries on a content channel.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A piece of the file being written, or the news that there will not
 * be one. A payload leads with one byte saying which — `0` `body`, `1`
 * `error` — and the rest is that variant's own bytes.
 *
 * | the channel ends with | means |
 * |-----------------------|-------|
 * | bodies, then a finish | that was the whole content |
 * | an `error`, then a finish | the full content was not streamed |
 *
 * Only a finish ends it. A write whose content ended in an error is
 * abandoned: the proxy discards what it wrote, and answers the scope
 * with an error of its own. A body is a `shared.containers.write_bytes`
 * response frame, which is what a piece of a file is anywhere; the
 * `error` beside it is the exchange's own — the server cannot supply
 * the content it was asked for: the caller's source went away, the
 * read it was piping stopped, whatever it knows.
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
