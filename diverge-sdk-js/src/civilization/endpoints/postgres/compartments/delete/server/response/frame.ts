// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A delete's answer: the compartment is gone, none is the one named,
 * it is not deletable, it is in use, unauthorized, or a failure. Exactly
 * one per scope, before the finish.
 */
export const Frame = z.union([
  /** The compartment is gone: its database, with everything in it, and its role. Tag `0`. */
  z.literal("deleted"),
  /** No compartment is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The compartment goes with what it is of and by no delete of its own, or what would keep it is there still; nothing changed. Tag `2`. */
  z.literal("not_deletable"),
  /** A container holds a connection through the compartment. Nothing changed: wait for the container to stop, and ask again. Tag `3`. */
  z.literal("in_use"),
  /** The authorizer refused the request; nothing changed. Tag `4`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `6`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `7`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `5`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const NOT_DELETABLE = 2;
const IN_USE = 3;
const UNAUTHORIZED = 4;
const UNAUTHORIZED_WITH_ERROR = 6;
const UNAUTHORIZED_WITH_MESSAGE = 7;
const ERROR = 5;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return "deleted";
    case NOT_FOUND:
      return "not_found";
    case NOT_DELETABLE:
      return "not_deletable";
    case IN_USE:
      return "in_use";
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
