// A resource read the run went down under, as the tool's log keeps it.

import { z } from "zod";

/**
 * A `Read` still open when the tool's run went down: its answer, kept
 * by the civilization just before the run's `inactive` and `undeployed`,
 * whose `reason` says why — see `lifecycle`. The caller was answered
 * with an error saying the read was interrupted.
 */
export const ReadInterrupted = z.object({
  /** The read's `logs_index`. */
  read: z.number().int().nonnegative(),
});
export type ReadInterrupted = z.infer<typeof ReadInterrupted>;
