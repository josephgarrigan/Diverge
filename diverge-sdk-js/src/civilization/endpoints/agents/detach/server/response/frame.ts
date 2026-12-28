// A detach's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/** What follows the `Active` tag, as JSON. */
const Active = z.object({
  /** The tools of those asked for that the agent is using, by their templates' ids: at least one. */
  templates: z.array(z.string()),
});

/**
 * A detach's answer: every tool is detached, no agent is the one named, the
 * agent is using some of the tools, forbidden, or a failure. Exactly one
 * per scope, before the finish.
 */
export const Frame = z.union([
  /** The agent's record lists none of the tools named. Tag `0`. */
  z.literal("detached"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The agent has a tool call or a resource read unanswered in the tools named here; nothing changed. Tag `2`, then `{"templates":[…]}`. */
  z.strictObject({ active: Active }),
  /** The account the request is served for holds no grant allowing it; nothing changed. Tag `3`. */
  z.literal("forbidden"),
  /** A failure. Every tool is as it was. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DETACHED = 0;
const NOT_FOUND = 1;
const ACTIVE = 2;
const FORBIDDEN = 3;
const ERROR = 4;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure, the tools in use for
 * `active`. A tag that names no variant is the `unexpected_tag` error.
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
    case FORBIDDEN:
      return "forbidden";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
