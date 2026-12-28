// A resource read that failed, as the tool's log keeps it.

import { z } from "zod";
import * as shared from "../../shared/error.js";

/**
 * A `Read` the tool did not answer, or answered with an error — in
 * the words the civilization has. An agent's read is asked of each served
 * tool in turn until one answers; each tool asked keeps its own read,
 * and each that did not hold the resource its own error.
 */
export const ReadError = z.object({
  /** The read's `logs_index`. */
  read: z.number().int().nonnegative(),
  /** The error, whole. */
  error: shared.Error,
});
export type ReadError = z.infer<typeof ReadError>;
