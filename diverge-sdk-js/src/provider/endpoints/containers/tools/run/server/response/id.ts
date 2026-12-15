// A tool container's id, and its server's name.

import { z } from "zod";
import { Source } from "../../../../../../../shared/containers/response/source.js";

/**
 * What the provider decided to call this tool container, where its
 * image came from, and what the MCP server inside it calls itself.
 *
 * The first two members are an agent container's `Id`
 * (`shared.containers.response.Id`), member for member. The third is
 * a tool container's alone: an agent container serves no MCP server
 * of its own.
 */
export const Id = z.object({
  /** The id itself: opaque, the provider's to mint, and the one thing that names this container anywhere else. See `shared.containers.response.Id`'s `id`. */
  id: z.string(),
  /** Where the provider took the container's image from. See `Source`. */
  source: Source,
  /**
   * The name the container's MCP server gives itself: its
   * `serverInfo.name`, as the proxy read it when the container's
   * program registered — see the container proxy's tools begin
   * `Registered`. The provider carries it as the proxy said it, and
   * reads nothing of it. A caller that merges this tool's list into
   * an agent's names it under this, folded: see
   * `shared.mcp.prefix.fold`.
   */
  name: z.string(),
});
export type Id = z.infer<typeof Id>;
