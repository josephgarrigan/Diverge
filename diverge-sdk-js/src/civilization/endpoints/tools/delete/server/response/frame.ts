// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Agent } from "../../../../../../civilization/key/agent.js";
import { Named } from "../../../../../authorizer/named.js";
import { skipEmpty } from "../../../../../../wire/encode.js";
import { Error } from "../../../../../../shared/error.js";

/** What follows the `InUse` tag, as JSON. */
const InUse = z.object({
  /** The agents that have it, in the order they came to. */
  agents: skipEmpty(z.array(Agent)),
  ...Named.shape,
});

/**
 * A delete's answer: the tool is deleted, no tool is the one named, something
 * has it or names it its authorizer, unauthorized, or a failure. Exactly one per scope, before the
 * finish.
 */
export const Frame = z.union([
  /** The tool is deleted. Tag `0`. */
  z.literal("deleted"),
  /** No tool is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The agents here have the tool, by their declaring it or their records listing it, and the accounts and templates here name it their authorizer: at least one of either. Nothing changed. Tag `2`, then `{"agents":[…],"accounts":[…],"agent_templates":[…],"tool_templates":[…]}`, each list absent when empty. */
  z.strictObject({ in_use: InUse }),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. The tool is as it was. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const IN_USE = 2;
const UNAUTHORIZED = 3;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 6;
const ERROR = 4;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure, what has the tool
 * or names it for `in_use`. A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return "deleted";
    case NOT_FOUND:
      return "not_found";
    case IN_USE:
      return { in_use: InUse.parse(jsonOf(rest)) };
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
