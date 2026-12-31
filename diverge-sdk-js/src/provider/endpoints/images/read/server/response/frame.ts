// What a server's response frame carries on a read scope's main
// stream.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Error } from "../../../../../../shared/error.js";
import { errorPayload, readError } from "../../../codec.js";

/**
 * Held, or not found, or the word that the provider has no source to
 * look in, or that it could not: the answer to the scope's request.
 * Exactly one of these is the FIRST response on channel `0`. A payload
 * leads with one byte saying which — `0` `held`, `1` `not_found`, `2`
 * `unsupported`, `3` `error` — and the rest is the platforms' JSON for
 * `held`, the error's JSON for `error`, and nothing for the other two.
 *
 * `held` keeps the scope open, every ask answered, until the caller's
 * cancel, the caller gone, or the caller reading no more; the others
 * are followed by the finish, no ask answered. An error is not a not
 * found: `not_found` is an answer, the provider looked and cannot
 * supply the image; an `error` is the absence of one.
 */
export const Frame = z.union([
  /** The provider can supply the image, and serves the scope: every platform of it the provider can supply, each once. Tag `0`, then the platforms as a JSON array of strings. */
  z.strictObject({ held: z.object({ platforms: z.array(z.string()) }) }),
  /** Neither the caller's Store nor a registry it is configured with, named by one of the image's references, has it. Tag `1`. */
  z.literal("not_found"),
  /** The provider has neither a Store nor any registry. Tag `2`. */
  z.literal("unsupported"),
  /** A failure. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const HELD = 0;
const NOT_FOUND = 1;
const UNSUPPORTED = 2;
const ERROR = 3;

/** A tag, then the platforms' or the error's JSON, or nothing. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "not_found") {
    return Uint8Array.of(NOT_FOUND);
  }
  if (frame === "unsupported") {
    return Uint8Array.of(UNSUPPORTED);
  }
  if ("held" in frame) {
    return tagged(HELD, json(z.array(z.string()), frame.held.platforms));
  }
  return errorPayload(ERROR, frame.error);
}

/** A frame out of its payload; a tag that names no variant is `unexpected_tag`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case HELD:
      return { held: { platforms: z.array(z.string()).parse(valueOf(rest)) } };
    case NOT_FOUND:
      return "not_found";
    case UNSUPPORTED:
      return "unsupported";
    case ERROR:
      return { error: readError(rest) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
