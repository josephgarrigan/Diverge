// An edit's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { ToolFailure } from "./tool_failure.js";

/** What follows the `PartlyEdited` tag, as JSON. */
const Partly = z.object({
  /** The changes to the agent's `tools` that were not made, in the order they were tried. */
  failed: z.array(ToolFailure),
});

/**
 * An edit's answer: the agent is as the request states, no agent is
 * the one named, a running agent refused a change it cannot take,
 * the new name is held, forbidden, or a failure. One per request,
 * with one byte saying which — `0` for `Edited`, `1` for `NotFound`,
 * `2` for `Active`, `3` for `InUse`, `4` for `Forbidden`, `5` for
 * `Error`, `6` for `PartlyEdited` — and only the last two carry
 * anything after it. The request is applied whole or not at all, but
 * for its changes to the agent's `tools`.
 *
 * # Each tool stands alone
 *
 * A patch may add tools and take tools, and each such change is made
 * or not by itself. The rules:
 *
 * 1. **Everything else first, whole.** What the patch changes besides
 *    `tools` is judged and made as one: where it is refused — any of
 *    the answers above — nothing of the request is made, its tools
 *    included.
 * 2. **Then each tool, in turn**: every entry taken, then every entry
 *    added or replaced. One that is refused, or fails, is left as it
 *    was and named in the answer; the rest are made, and stay made.
 * 3. **`Edited` says every one was made**; `PartlyEdited` says which
 *    were not, and why, and that the rest of the request was.
 */
export const Frame = z.union([
  /** The agent is as the request states. Tag `0`. */
  z.literal("edited"),
  /** No agent is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The agent runs, and the patch changes more than appending FUSE mounts; nothing changed. Tag `2`. */
  z.literal("active"),
  /** The name the patch gives is another agent's; nothing changed. Tag `3`. */
  z.literal("in_use"),
  /** The account the request is served for holds no grant allowing it; nothing changed. Tag `4`. */
  z.literal("forbidden"),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `5`. */
  z.strictObject({ error: Error }),
  /** The agent is as the request states but for the tools named here, each as it was: at least one, and each with why. Tag `6`, then `{"failed":[…]}`. See `ToolFailure`. */
  z.strictObject({ partly_edited: Partly }),
]);
export type Frame = z.infer<typeof Frame>;

const EDITED = 0;
const NOT_FOUND = 1;
const ACTIVE = 2;
const IN_USE = 3;
const FORBIDDEN = 4;
const ERROR = 5;
const PARTLY_EDITED = 6;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure, the failed tools for an
 * edit made in part. A tag that names no variant is the
 * `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case EDITED:
      return "edited";
    case NOT_FOUND:
      return "not_found";
    case ACTIVE:
      return "active";
    case IN_USE:
      return "in_use";
    case FORBIDDEN:
      return "forbidden";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    case PARTLY_EDITED:
      return { partly_edited: Partly.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
