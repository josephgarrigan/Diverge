// A tool call, as the tool's log keeps it.

import { z } from "zod";
import { Caller } from "../../shared/mcp/attestation/caller.js";

/**
 * A `tools/call` the civilization routed into the tool: who asked, as the
 * civilization established it, the tool's own name for what was called —
 * never the prefixed name the caller saw — and the arguments, as they
 * came.
 */
export const Call = z.object({
  /** Who asked: an agent, by its own container or by a client's `agents.connect` run as it. */
  caller: Caller,
  /** The tool's own name for what was called. */
  name: z.string(),
  /** The arguments, as they came; absent when the call carried none. */
  arguments: z.record(z.string(), z.json()).optional(),
});
export type Call = z.infer<typeof Call>;
