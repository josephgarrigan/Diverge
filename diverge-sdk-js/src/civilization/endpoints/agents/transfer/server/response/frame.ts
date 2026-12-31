// A transfer's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A transfer's answer: it landed, no agent is the one named or nothing is
 * at the path, no agent or tool is the destination's, unauthorized, or a
 * failure. Exactly one per scope, before the finish; a file is at the
 * destination whole or as it was, never the half between, and files that
 * landed before a failure stay.
 */
export const Frame = z.union([
  /** Everything landed. Tag `0`. */
  z.literal("transferred"),
  /** No agent is the one named, or nothing is at the path; nothing landed. Tag `1`. */
  z.literal("not_found"),
  /** The destination names an agent or a tool that is none; nothing landed. Tag `2`. */
  z.literal("no_destination"),
  /** The authorizer refused the request; nothing changed. Tag `4`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `3`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `5`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const TRANSFERRED = 0;
const NOT_FOUND = 1;
const NO_DESTINATION = 2;
const UNAUTHORIZED = 4;
const UNAUTHORIZED_WITH_ERROR = 3;
const UNAUTHORIZED_WITH_MESSAGE = 6;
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
    case TRANSFERRED:
      return "transferred";
    case NOT_FOUND:
      return "not_found";
    case NO_DESTINATION:
      return "no_destination";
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
