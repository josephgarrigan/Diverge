// A detach's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/** What follows the `Active` tag, as JSON. */
const Active = z.object({
  /** The tools of those asked for that the agent is using, by their templates' ids: at least one. */
  templates: z.array(z.string()),
});

/** What follows the `InTemplate` tag, as JSON. */
const InTemplate = z.object({
  /** Those of the ones asked for that the agent's template lists, by id: at least one. */
  templates: z.array(z.string()),
});

/**
 * A detach's answer: every tool is detached, no agent is the one named, the
 * agent's own template lists some of the tools, the agent is using some of
 * the tools, unauthorized, or a failure. Exactly one
 * per scope, before the finish.
 */
export const Frame = z.union([
  /** The agent's record lists none of the tools named. Tag `0`. */
  z.literal("detached"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The agent has a tool call or a resource read unanswered in the tools named here; nothing changed. Tag `2`, then `{"templates":[…]}`. */
  z.strictObject({ active: Active }),
  /** The agent's own template lists the tool templates named here, so none of those is ever taken; nothing changed. Tag `7`, then `{"templates":[…]}`. */
  z.strictObject({ in_template: InTemplate }),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. Every tool is as it was. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DETACHED = 0;
const NOT_FOUND = 1;
const ACTIVE = 2;
const IN_TEMPLATE = 7;
const UNAUTHORIZED = 3;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 6;
const ERROR = 4;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure, the tools in use for
 * `active`, those of the template for `in_template`. A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DETACHED:
      return "detached";
    case NOT_FOUND:
      return "not_found";
    case ACTIVE:
      return { active: Active.parse(jsonOf(rest)) };
    case IN_TEMPLATE:
      return { in_template: InTemplate.parse(jsonOf(rest)) };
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
