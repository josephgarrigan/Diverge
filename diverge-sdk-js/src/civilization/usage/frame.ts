// A usage's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../wire/decode.js";
import { Error } from "../../shared/error.js";

/** How much a container is using, in bytes, as the provider measured it when it answered. */
export const Usage = z.object({
  /** The count, in bytes. */
  bytes: z.number().int().nonnegative(),
});
export type Usage = z.infer<typeof Usage>;

/**
 * A usage's answer: the count, or why there is none. One per scope,
 * before the finish that ends it.
 */
export const Frame = z.union([
  /** The count, as the provider measured it when it answered. Tag `0`. */
  z.strictObject({ usage: Usage }),
  /** The thing named is there and has no container running now; nothing was started. Tag `1`. */
  z.literal("not_deployed"),
  /** The provider the container runs on does not hold this count out. Tag `2`. */
  z.literal("unsupported"),
  /** Nothing of the caller's is the one named. Tag `3`. */
  z.literal("not_found"),
  /** The authorizer refused the request; nothing was asked. Tag `4`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through. The error says why. Tag `6`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `7`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure: the provider's, or the civilization's where it could not ask. Tag `5`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const USAGE = 0;
const NOT_DEPLOYED = 1;
const UNSUPPORTED = 2;
const NOT_FOUND = 3;
const UNAUTHORIZED = 4;
const ERROR = 5;
const UNAUTHORIZED_WITH_ERROR = 6;
const UNAUTHORIZED_WITH_MESSAGE = 7;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare answer.
 * A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case USAGE:
      return { usage: Usage.parse(jsonOf(rest)) };
    case NOT_DEPLOYED:
      return "not_deployed";
    case UNSUPPORTED:
      return "unsupported";
    case NOT_FOUND:
      return "not_found";
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
