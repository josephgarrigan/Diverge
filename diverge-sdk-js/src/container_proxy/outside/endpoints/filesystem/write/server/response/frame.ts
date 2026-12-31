// What a server's response frame carries for a write.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * The file landed, or it did not. A payload leads with one byte saying
 * which — `0` `written`, `1` `error` — and the rest is that variant's
 * own bytes: nothing for `written`, which is a
 * `shared.containers.write_path` response frame and means the same
 * thing wherever the exchange happens; the error's JSON for `error`,
 * the exchange's own: a missing parent, a destination that cannot be
 * replaced, content that ended in an error.
 *
 * | the scope ends with | means |
 * |---------------------|-------|
 * | a `written`, then a finish | the file is at the path |
 * | an `error`, then a finish | it is not, and nothing partial is |
 *
 * Only a finish ends it, and it comes only once the content channel
 * has: the proxy answers when it knows.
 */
export const Frame = z.union([
  /** The file is at the path. Tag `0`. */
  z.literal("written"),
  /** A failure. Tag `1`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const WRITTEN = 0;
const ERROR = 1;

/** The tag, and for the error its JSON. */
export function encode(frame: Frame): Uint8Array {
  return frame === "written" ? tagged(WRITTEN) : tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case WRITTEN:
      return "written";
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
