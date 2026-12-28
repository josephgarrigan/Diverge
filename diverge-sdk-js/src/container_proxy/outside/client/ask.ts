// One ask a proxy opens on a begin scope, owned.

import * as agents from "../endpoints/agents/begin/server/channel_request/frame.js";
import * as tools from "../endpoints/tools/begin/server/channel_request/frame.js";
import type { Connect } from "../../../shared/containers/postgres/request/connect.js";
import type * as call_tool from "../../../shared/mcp/call_tool/request/request.js";
import type * as list_resources from "../../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../../shared/mcp/list_tools/request/request.js";
import type * as read_resource from "../../../shared/mcp/read_resource/request/request.js";

/**
 * What the proxy asks the server for on a begin scope, in the one
 * form both families' frames convert into, so the relay of each is
 * written once: an agent container's are the database connections,
 * the civilization connection and the five MCP exchanges outward, a tool
 * container's the database connections and the civilization connection.
 *
 * | variant | asks for |
 * |---------|----------|
 * | `postgres` | the proxy's half of a database connection, by the id the proxy minted and the scope the driver dialled |
 * | `civilization` | a civilization connection the program opened, by the id the proxy minted |
 * | `mcp_list_tools` | what tools the caller's servers have |
 * | `mcp_list_resources` | what resources they have |
 * | `mcp_call_tool` | run one of their tools |
 * | `mcp_read_resource` | read one of their resources |
 * | `mcp_notifications` | everything they say on their own account |
 */
export type Ask =
  | { readonly postgres: Connect }
  | { readonly civilization: number }
  | { readonly mcp_list_tools: list_tools.Request }
  | { readonly mcp_list_resources: list_resources.Request }
  | { readonly mcp_call_tool: call_tool.Request }
  | { readonly mcp_read_resource: read_resource.Request }
  | "mcp_notifications";

/** An agent container's ask, as an `Ask`. */
export function fromAgents(frame: agents.Frame): Ask {
  if (frame === "mcp_notifications") {
    return "mcp_notifications";
  }
  if ("postgres" in frame) {
    return { postgres: frame.postgres };
  }
  if ("civilization" in frame) {
    return { civilization: frame.civilization.connection_id };
  }
  return frame;
}

/** A tool container's ask, as an `Ask`. */
export function fromTools(frame: tools.Frame): Ask {
  return "postgres" in frame ? { postgres: frame.postgres } : { civilization: frame.civilization.connection_id };
}
