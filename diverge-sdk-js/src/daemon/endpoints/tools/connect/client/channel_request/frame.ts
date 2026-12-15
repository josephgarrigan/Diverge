// What a client asks on the channels it opens on a connect.

import { tagged } from "../../../../../../wire/encode.js";
import { channelCancel, scope, withChannels, type Cancels } from "../../../../../../wire/cancel.js";
import * as call_tool from "../../../../../../shared/mcp/call_tool/request/request.js";
import * as list_resources from "../../../../../../shared/mcp/list_resources/request/request.js";
import * as list_tools from "../../../../../../shared/mcp/list_tools/request/request.js";
import * as notifications from "../../../../../../shared/mcp/notifications/request/request.js";
import * as read_resource from "../../../../../../shared/mcp/read_resource/request/request.js";

/**
 * What a client asks the daemon for on a connect, each on a channel
 * of its own: the disconnect, tag `0`, carrying nothing — the scope's
 * cancel, which needs no room, is acted on where it arrives, is
 * answered by its channel's bare finish and then the scope's, and lets
 * go of the tool: the scope holds it no more, a tool held by nothing
 * else stops, and one that no agent has is deleted — the cancel of
 * one notifications channel, tag `6`,
 * the channel's number after it, a `u32` big-endian, answered by a
 * bare finish and ending that channel alone — or one of the five MCP
 * exchanges, tag `1` to `5`, carrying the exchange's request as
 * `shared.mcp` writes it: the params as JSON and nothing in front,
 * no JSON-RPC envelope, the tag byte the whole of the distinction.
 * The daemon answers each on its channel with the exchange's frame.
 */
export type Frame =
  | "disconnect"
  | { readonly mcp_list_tools: list_tools.Request }
  | { readonly mcp_list_resources: list_resources.Request }
  | { readonly mcp_call_tool: call_tool.Request }
  | { readonly mcp_read_resource: read_resource.Request }
  | "mcp_notifications"
  | { readonly mcp_notifications_cancel: number };

const DISCONNECT = 0;
const MCP_LIST_TOOLS = 1;
const MCP_LIST_RESOURCES = 2;
const MCP_CALL_TOOL = 3;
const MCP_READ_RESOURCE = 4;
const MCP_NOTIFICATIONS = 5;
const MCP_NOTIFICATIONS_CANCEL = 6;

/** The tag, then the exchange's request as it writes itself; the tag alone for the two that carry nothing. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "disconnect") {
    return tagged(DISCONNECT);
  }
  if (frame === "mcp_notifications") {
    return tagged(MCP_NOTIFICATIONS, notifications.encode(null));
  }
  if ("mcp_notifications_cancel" in frame) {
    return channelCancel(MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel);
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

/**
 * What the request says of cancels (see `wire/cancel.ts`): the
 * disconnect ends its scope, and a notifications channel has a cancel
 * of its own.
 */
export const CANCELS: Cancels = withChannels(scope(DISCONNECT), [[MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL]]);
