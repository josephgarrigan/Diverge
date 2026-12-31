// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Named } from "../../../../../authorizer/named.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A delete's answer: the agent is gone, no agent is the one named,
 * the agent is active or a tool that would go with it is, a tool it owns
 * is an authorizer, unauthorized,
 * or a failure.
 */
export const Frame = z.union([
  /** The agent is gone, and its name may be given again; gone too are the tools it owned, and the tool templates that named one their authorizer. Tag `0`. */
  z.literal("deleted"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The agent is active — a loop is running in it, or an exchange is in flight for it — or a tool that would go with it is, a call or a read that tool was asked still unanswered; it was left as it is, and nothing was deleted. Tag `2`. */
  z.literal("active"),
  /** A tool that would go with the agent is the authorizer of what is named here, which would stay, and nothing was deleted. A tool template that is the agent's alone is never named: it goes with the agent. Tag `6`, then `{"accounts":[…],"agent_templates":[…],"tool_templates":[…]}`, each list absent when empty. */
  z.strictObject({ in_use: Named }),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `7`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const ACTIVE = 2;
const UNAUTHORIZED = 3;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 7;
const ERROR = 4;
const IN_USE = 6;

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
    case ACTIVE:
      return "active";
    case IN_USE:
      return { in_use: Named.parse(jsonOf(rest)) };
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
