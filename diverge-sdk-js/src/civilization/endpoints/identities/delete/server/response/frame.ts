// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A delete's answer: the identity is gone, no identity is the one named,
 * unauthorized, the identity is in use or is one that is not deleted here, or a
 * failure. Exactly one per scope, before the finish.
 */
export const Frame = z.union([
  /** The identity is gone from the civilization's database, with its key and its tags. Tag `0`. */
  z.literal("deleted"),
  /** No identity is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `7`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `8`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** The identity is a file on the civilization's host and not in its database: it is removed there. Nothing changed. Tag `4`. */
  z.literal("filesystem"),
  /** The identity is the civilization's own, which is not deleted; nothing changed. Tag `5`. */
  z.literal("own"),
  /** A record of a remote civilization names the identity as our account there: the record is deleted first. Nothing changed. Tag `6`. */
  z.literal("in_use"),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 7;
const UNAUTHORIZED_WITH_MESSAGE = 8;
const ERROR = 3;
const FILESYSTEM = 4;
const OWN = 5;
const IN_USE = 6;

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
    case FILESYSTEM:
      return "filesystem";
    case OWN:
      return "own";
    case IN_USE:
      return "in_use";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
