// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A delete's answer: the account is gone — every connection a client
 * had as it closed — no account is the one named, unauthorized, or a
 * failure. Exactly one per scope, before the finish.
 */
export const Frame = z.union([
  /** The account is gone, and every connection a client had as it closed. Tag `0`. */
  z.literal("deleted"),
  /** No account is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** The account named is an administrator: the civilization's configuration names its identity, and an administrator is not deleted while it does. Nothing changed. Tag `4`. */
  z.literal("administrator"),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const ADMINISTRATOR = 4;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 6;
const ERROR = 3;

/**
 * A frame out of its payload: the tag byte, then the error's value for a
 * failure. A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return "deleted";
    case NOT_FOUND:
      return "not_found";
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case ADMINISTRATOR:
      return "administrator";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
