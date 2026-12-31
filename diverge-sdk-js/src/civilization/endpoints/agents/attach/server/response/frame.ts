// An attach's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * An attach's answer: the agent has the tool, no agent is the one named, no
 * template is, the agent's own template lists the tool, unauthorized, or a
 * failure. Exactly one per scope, before the
 * finish.
 */
export const Frame = z.union([
  /** The agent has the tool, and its record lists it. Tag `0`. */
  z.literal("attached"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** No tool template of the civilization's is the one named; nothing changed. Tag `2`. */
  z.literal("template_not_found"),
  /** The agent's own template lists the tool template, so the agent has the tool and always will; nothing changed. Tag `7`. */
  z.literal("in_template"),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. The agent was not given the tool, and never saw it. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const ATTACHED = 0;
const NOT_FOUND = 1;
const TEMPLATE_NOT_FOUND = 2;
const IN_TEMPLATE = 7;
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
    case ATTACHED:
      return "attached";
    case NOT_FOUND:
      return "not_found";
    case TEMPLATE_NOT_FOUND:
      return "template_not_found";
    case IN_TEMPLATE:
      return "in_template";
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
