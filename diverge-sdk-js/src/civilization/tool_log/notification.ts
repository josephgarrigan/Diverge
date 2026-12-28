// A notification a tool sent, as the tool's log keeps it.

import { z } from "zod";
import { Caller } from "../../shared/mcp/attestation/caller.js";

/**
 * One notification the tool sent, whole, as the tool sent it: MCP's
 * own JSON — `method` and `params` — kept as it came, so a
 * notification this SDK does not know is kept as well as one it
 * does; and whom it reached — the caller whose MCP session the tool
 * sent it on.
 */
export const Notification = z.object({
  /** The caller whose session it was sent on. */
  to: Caller,
  /** The notification. */
  notification: z.json(),
});
export type Notification = z.infer<typeof Notification>;
