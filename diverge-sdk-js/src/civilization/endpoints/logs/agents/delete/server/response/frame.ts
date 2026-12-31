// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";
import { Agent } from "../../../../../../reference/agent.js";

/** What follows the `Deleted` tag, as JSON. */
const Deleted = z.object({
  /** How many went, of all the logs together: `0` where none was within the limits, or none that was could go. */
  count: z.number().int().nonnegative(),
  /** How many were within the limits and stayed: what reads as one with an entry past them or may still go on, what came after it, and the start of a run still up. */
  skipped: z.number().int().nonnegative(),
});

/** What follows the `NotFound` tag, as JSON. */
const NotFound = z.object({
  /** Those that are none, as they were named: at least one. */
  agents: z.array(Agent),
});

/**
 * A delete's answer: the entries are gone, some of the agents named are
 * none, unauthorized, or a failure. Exactly one per scope, before the
 * finish.
 */
export const Frame = z.union([
  /** The entries are gone. Tag `0`, then `{"count":…,"skipped":…}`. */
  z.strictObject({ deleted: Deleted }),
  /** Some of the agents named are none the civilization has; nothing changed, in any log. Tag `1`, then `{"agents":[…]}`. */
  z.strictObject({ not_found: NotFound }),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `5`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. Nothing changed. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 4;
const UNAUTHORIZED_WITH_MESSAGE = 5;
const ERROR = 3;

/**
 * A frame out of its payload: the tag byte, then the variant's own JSON,
 * parsed as what the tag promised. A tag that names no variant is the
 * `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return { deleted: Deleted.parse(jsonOf(rest)) };
    case NOT_FOUND:
      return { not_found: NotFound.parse(jsonOf(rest)) };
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
