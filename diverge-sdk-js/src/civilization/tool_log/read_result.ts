// A resource read's result, as the tool's log keeps it.

import { z } from "zod";
import { ReadResourceResultSchema } from "../../shared/mcp/rmcp.js";

/** The tool's answer to a `Read`, whole. */
export const ReadResult = z.object({
  /** The read's `logs_index`. */
  read: z.number().int().nonnegative(),
  /** The result. */
  result: ReadResourceResultSchema,
});
export type ReadResult = z.infer<typeof ReadResult>;
