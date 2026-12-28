// A resource read, as the tool's log keeps it.

import { z } from "zod";
import { Caller } from "../../shared/mcp/attestation/caller.js";

/**
 * A `resources/read` the civilization routed into the tool: who asked and
 * which resource.
 */
export const Read = z.object({
  /** Who asked: an agent, by its own container or by a client's `agents.connect` run as it. */
  caller: Caller,
  /** The resource's URI. */
  uri: z.string(),
});
export type Read = z.infer<typeof Read>;
