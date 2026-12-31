// A rename's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A rename's answer: the agent is named as asked, no agent is the one
 * named, the name is another's, unauthorized, or a failure. Exactly one per
 * scope, before the finish.
 */
export const Frame = z.union([
  /** The agent has the name asked for, or none where none was. Tag `0`. */
  z.literal("renamed"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The name is another agent's; nothing changed. Tag `2`. */
  z.literal("in_use"),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. The agent is named as it was. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const RENAMED = 0;
const NOT_FOUND = 1;
const IN_USE = 2;
const UNAUTHORIZED = 3;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 6;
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
    case RENAMED:
      return "renamed";
    case NOT_FOUND:
      return "not_found";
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
