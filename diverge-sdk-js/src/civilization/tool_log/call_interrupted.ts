// A tool call the run went down under, as the tool's log keeps it.

import { z } from "zod";

/**
 * A `Call` still open when the tool's run went down: its answer, kept
 * by the civilization just before the run's `inactive` and `undeployed`,
 * whose `reason` says why — see `lifecycle`. The caller was answered
 * with an error saying the call was interrupted.
 */
export const CallInterrupted = z.object({
  /** The call's `logs_index`. */
  call: z.number().int().nonnegative(),
});
export type CallInterrupted = z.infer<typeof CallInterrupted>;
