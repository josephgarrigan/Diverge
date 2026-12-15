// One tool an edit did not add, or did not take.

import { z } from "zod";
import { Error } from "../../../../../../shared/error.js";

/**
 * Why one change to an agent's `tools` was not made. Snake case on
 * the wire, a bare word or `{"error":…}`.
 */
export const ToolRefusal = z.union([
  /** The entry was to be taken, and the agent has a tool call or a resource read into that tool unanswered: its own program's, or one made as it on a connect. The tool is the agent's still. */
  z.literal("active"),
  /** No grant the caller holds allows the change over this template and this agent together. */
  z.literal("forbidden"),
  /** The entry was to be added, and its key is no tool template the daemon has; or, for another daemon's tool, the daemon named is no record of this one's. */
  z.literal("not_found"),
  /** The change could not be made: a tool the daemon could not make or could not deploy, in the daemon's own words. Nothing of this entry was kept. */
  z.strictObject({ error: Error }),
]);
export type ToolRefusal = z.infer<typeof ToolRefusal>;

/**
 * One change to an agent's `tools` that was not made: the template
 * the entry is keyed by, and why. Every other change the edit asked
 * was made.
 */
export const ToolFailure = z.object({
  /** The tool template, by id: the key of the entry the patch added, replaced or took. */
  template: z.string(),
  /** Why the entry is as it was: see `ToolRefusal`. */
  reason: ToolRefusal,
});
export type ToolFailure = z.infer<typeof ToolFailure>;
