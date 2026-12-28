// A respond's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A respond's answer: the answer was taken, no request pending made of
 * the caller has the id — none ever had it, it was answered already,
 * its creator took it back, or it is made of others — the request
 * takes no answer, forbidden (an account that is one no more), or a
 * failure. Exactly one per scope, before the finish.
 */
export const Frame = z.union([
  /** The answer was taken: it is the request's, and its creator is sent it. Tag `0`. */
  z.literal("responded"),
  /** No request pending made of the caller has the id; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The request takes no answer; it stands as it did. Tag `2`. */
  z.literal("not_respondable"),
  /** The account the request is served for is one no more; nothing changed. Tag `3`. */
  z.literal("forbidden"),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const RESPONDED = 0;
const NOT_FOUND = 1;
const NOT_RESPONDABLE = 2;
const FORBIDDEN = 3;
const ERROR = 4;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case RESPONDED:
      return "responded";
    case NOT_FOUND:
      return "not_found";
    case NOT_RESPONDABLE:
      return "not_respondable";
    case FORBIDDEN:
      return "forbidden";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
