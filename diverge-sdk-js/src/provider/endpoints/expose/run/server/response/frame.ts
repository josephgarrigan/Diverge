// What a server's response frame carries for an expose run.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * An expose run's answer: the path exposed, and then nothing for as
 * long as the scope lives — or a refusal. A payload leads with one
 * byte saying which, and the rest is the error's JSON for `error`,
 * and nothing for the others.
 *
 * | the scope | means |
 * |-----------|-------|
 * | exposed, then nothing, and stays open | the path is exposed; every request to it is forwarded |
 * | unsupported, then a finish | it is not: the provider does not expose |
 * | already exposed, then a finish | it is not: the caller's identity exposes that path already |
 * | an error, then a finish | it is not: the path is not valid |
 * | a finish, after exposed | the exposure is over — the cancel, or the connection |
 */
export const Frame = z.union([
  /** The path is exposed, from this response to the scope's finish. Tag `0`. */
  z.literal("exposed"),
  /** A refusal in the provider's words, `{"kind":"invalid"}` for a path that is not valid; the finish follows. Tag `1`. */
  z.strictObject({ error: Error }),
  /** Refused: the provider does not state the `expose` capability. Tag `2`. */
  z.literal("unsupported"),
  /** Refused: the caller's identity exposes this path already, on this connection or on another. Tag `3`. */
  z.literal("already_exposed"),
]);
export type Frame = z.infer<typeof Frame>;

const EXPOSED = 0;
const ERROR = 1;
const UNSUPPORTED = 2;
const ALREADY_EXPOSED = 3;

/** The tag, then the error's JSON, or nothing. */
export function encode(frame: Frame): Uint8Array {
  switch (frame) {
    case "exposed":
      return tagged(EXPOSED);
    case "unsupported":
      return tagged(UNSUPPORTED);
    case "already_exposed":
      return tagged(ALREADY_EXPOSED);
    default:
      return tagged(ERROR, json(Error, frame.error));
  }
}

/** A frame out of its payload. A tag that names no variant is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case EXPOSED:
      return "exposed";
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    case UNSUPPORTED:
      return "unsupported";
    case ALREADY_EXPOSED:
      return "already_exposed";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
