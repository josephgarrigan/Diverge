// A create's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A create's answer: the compartment is made, it was there already,
 * what it would be of is not there, forbidden, or a failure. Exactly
 * one per scope, before the finish. `exists` and `not_found` are
 * ANSWERS: the daemon looked, nothing changed and nothing is retried.
 * An `error` is the absence of an answer, and nothing was made.
 */
export const Frame = z.union([
  /** The compartment is made: its record, its role and its database, holding nothing and carrying no tag. Tag `0`. */
  z.literal("created"),
  /** The compartment was on record already; nothing changed. Tag `1`. */
  z.literal("exists"),
  /** What the compartment would be of is not there: no such agent, tool, dependency tool or template, or an image no template contains. Nothing was made. Tag `2`. */
  z.literal("not_found"),
  /** The account the request is served for holds no grant allowing it; nothing changed. Tag `3`. */
  z.literal("forbidden"),
  /** A failure; nothing was made. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const CREATED = 0;
const EXISTS = 1;
const NOT_FOUND = 2;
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
    case CREATED:
      return "created";
    case EXISTS:
      return "exists";
    case NOT_FOUND:
      return "not_found";
    case FORBIDDEN:
      return "forbidden";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
