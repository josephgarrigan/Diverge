// A size's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { Subject } from "../../../subject.js";

/** How many bytes, of all the logs asked of together. */
const Bytes = z.number().int().nonnegative();

/** What follows the `NotFound` tag, as JSON. */
const NotFound = z.object({
  /** Those that are none, as they were named: at least one. */
  of: z.array(Subject),
});

/**
 * A size's answer: the bytes, some of those named are none,
 * unauthorized, or a failure. Exactly one per scope, before the
 * finish.
 */
export const Frame = z.union([
  /** How many bytes, of all the logs asked of together. Tag `0`, then the number. */
  z.strictObject({ bytes: Bytes }),
  /** Some of those named are none the civilization has. Tag `1`, then `{"of":[…]}`. */
  z.strictObject({ not_found: NotFound }),
  /** The authorizer refused the request. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more. Its message, as it wrote it. Tag `5`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const BYTES = 0;
const NOT_FOUND = 1;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 4;
const UNAUTHORIZED_WITH_MESSAGE = 5;
const ERROR = 3;

/**
 * A frame out of its payload: the tag byte, then the variant's own JSON,
 * parsed as what the tag promised. A tag that names no variant is the
 * `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BYTES:
      return { bytes: Bytes.parse(jsonOf(rest)) };
    case NOT_FOUND:
      return { not_found: NotFound.parse(jsonOf(rest)) };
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
