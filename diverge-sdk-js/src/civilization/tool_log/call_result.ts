// A tool call's result, as the tool's log keeps it.

import { z } from "zod";
import { CallToolResultSchema } from "../../shared/mcp/rmcp.js";

/**
 * The tool's answer to a `Call`, whole, as the tool gave it — an
 * answer the tool marked an error among them, since that is the
 * tool's word and not a failure to answer.
 */
export const CallResult = z.object({
  /** The call's `logs_index`. */
  call: z.number().int().nonnegative(),
  /** The result. */
  result: CallToolResultSchema,
});
export type CallResult = z.infer<typeof CallResult>;
