// What the daemon tells of a tool it connected.

import { z } from "zod";
import { Image } from "../../../../../../daemon/endpoints/agents/create/client/request/image.js";

/**
 * What the connecting daemon cannot see of the tool, since the
 * daemon that answers ran its container and the connecting daemon
 * did not: the image the container was made from, the template the
 * tool was made from, and the name the tool's MCP server gives
 * itself. The connecting daemon attests the first two on everything
 * the tool answers its agents, as its own stamp of the tool — see
 * `shared.mcp.attestation` — in place of whatever the answering
 * daemon stamped, and merges the tool's list into its agents' under
 * the third, folded: see `shared.mcp.prefix.fold`.
 */
export const Connected = z.object({
  /** The image the tool's container was made from. */
  image: Image,
  /** The template the tool was made from, by id. */
  template: z.string(),
  /** The name the tool's MCP server gives itself: its `serverInfo.name`, as the tool's run told it. */
  name: z.string(),
});
export type Connected = z.infer<typeof Connected>;
