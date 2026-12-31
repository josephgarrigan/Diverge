// A create's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { Created } from "./created.js";

/**
 * A create's answer: the agent exists, and what names it; the name is
 * held; unauthorized; or a failure. The first carries the agent as JSON
 * after its tag, the last the error, and the two between nothing.
 */
export const Frame = z.union([
  /** The agent exists: its template, its index, and its name if the request gave one. Tag `0`. */
  z.strictObject({ created: Created }),
  /** The name is an agent's of the caller's already; nothing changed. Tag `1`. */
  z.literal("in_use"),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `5`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const CREATED = 0;
const IN_USE = 1;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 4;
const UNAUTHORIZED_WITH_MESSAGE = 5;
const ERROR = 3;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — the agent for a create,
 * nothing for a bare answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case CREATED:
      return { created: Created.parse(jsonOf(rest)) };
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
