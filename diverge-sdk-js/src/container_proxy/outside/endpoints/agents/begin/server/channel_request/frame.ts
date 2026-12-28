// What a server's channel request frame carries for an agent container
// begin.

import { DecodeError, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as connect from "../../../../../../../shared/containers/postgres/request/connect.js";
import * as call_tool from "../../../../../../../shared/mcp/call_tool/request/request.js";
import * as list_resources from "../../../../../../../shared/mcp/list_resources/request/request.js";
import * as list_tools from "../../../../../../../shared/mcp/list_tools/request/request.js";
import * as notifications from "../../../../../../../shared/mcp/notifications/request/request.js";
import * as read_resource from "../../../../../../../shared/mcp/read_resource/request/request.js";

/**
 * What the proxy asks the server for once an agent container has
 * begun. A payload leads with one byte saying which, and the rest is
 * that variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `postgres`: the proxy's half of a database connection the container's driver opened, by an id the proxy minted and the scope whose listener the driver dialled; what comes back is everything the database says, and the server opens the other half, or declines by finishing this one with nothing before it |
 * | `1` | `mcp_list_tools`: what tools the caller's servers have |
 * | `2` | `mcp_list_resources`: what resources they have |
 * | `3` | `mcp_call_tool`: run one of their tools |
 * | `4` | `mcp_read_resource`: read one of their resources |
 * | `5` | `mcp_notifications`: everything they say on their own account |
 * | `6` | `civilization`: a civilization connection the program opened, by the id the proxy minted — the proxy's half, on which comes everything the CIVILIZATION says; its finish is the connection closed, an empty finish the connection declined |
 *
 * Seven: everything an agent container asks of the world outside — its
 * database connections, its tool calls outward to the caller's MCP servers,
 * its civilization connection — which the server relays to the caller as
 * the provider protocol's own channel requests. A tool container's begin
 * has the first and the last, and no tool call outward.
 */
export type Frame =
  | { readonly postgres: connect.Connect }
  | { readonly mcp_list_tools: list_tools.Request }
  | { readonly mcp_list_resources: list_resources.Request }
  | { readonly mcp_call_tool: call_tool.Request }
  | { readonly mcp_read_resource: read_resource.Request }
  | "mcp_notifications"
  | { readonly civilization: civilization.Civilization };

const POSTGRES = 0;
const MCP_LIST_TOOLS = 1;
const MCP_LIST_RESOURCES = 2;
const MCP_CALL_TOOL = 3;
const MCP_READ_RESOURCE = 4;
const MCP_NOTIFICATIONS = 5;
const CIVILIZATION = 6;

/** The tag, then the ask's own bytes. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "mcp_notifications") {
    return tagged(MCP_NOTIFICATIONS, notifications.encode(null));
  }
  if ("postgres" in frame) {
    return tagged(POSTGRES, connect.encodeConnect(frame.postgres));
  }
  if ("civilization" in frame) {
    return tagged(CIVILIZATION, civilization.encode(frame.civilization));
  }
  if ("mcp_list_tools" in frame) {
    return tagged(MCP_LIST_TOOLS, list_tools.encode(frame.mcp_list_tools));
  }
  if ("mcp_list_resources" in frame) {
    return tagged(MCP_LIST_RESOURCES, list_resources.encode(frame.mcp_list_resources));
  }
  if ("mcp_call_tool" in frame) {
    return tagged(MCP_CALL_TOOL, call_tool.encode(frame.mcp_call_tool));
  }
  return tagged(MCP_READ_RESOURCE, read_resource.encode(frame.mcp_read_resource));
}

/** Params that did not parse, as the one `body` failure all five MCP asks share. */
function params<T>(read: () => T): T {
  try {
    return read();
  } catch (cause) {
    throw cause instanceof DecodeError ? cause : new DecodeError("body", undefined, cause);
  }
}

/** An ask out of its payload; a tag that names none is `unexpected_tag`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case POSTGRES:
      return { postgres: connect.decodeConnect(rest) };
    case MCP_LIST_TOOLS:
      return { mcp_list_tools: params(() => list_tools.decode(rest)) };
    case MCP_LIST_RESOURCES:
      return { mcp_list_resources: params(() => list_resources.decode(rest)) };
    case MCP_CALL_TOOL:
      return { mcp_call_tool: params(() => call_tool.decode(rest)) };
    case MCP_READ_RESOURCE:
      return { mcp_read_resource: params(() => read_resource.decode(rest)) };
    case MCP_NOTIFICATIONS:
      return "mcp_notifications";
    case CIVILIZATION:
      return { civilization: civilization.decode(rest) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
