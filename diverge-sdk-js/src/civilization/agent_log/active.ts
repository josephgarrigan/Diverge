// The agent beginning to work: the mark the log keeps.

import { z } from "zod";

/** `Active`'s discriminator: always `active`. */
export const ActiveType = z.literal("active");
export type ActiveType = z.infer<typeof ActiveType>;

/**
 * The agent began working: a loop runs in it, or an MCP exchange its
 * own container asked for is in flight. An exchange run as it through
 * `agents.connect` is neither. `type` is the string `active`, and
 * nothing lies beside it. Kept only between the run's `deployed` and its `undeployed`, and
 * only on a change.
 */
export const Active = z.object({
  /** Which kind this is. */
  type: ActiveType,
});
export type Active = z.infer<typeof Active>;
