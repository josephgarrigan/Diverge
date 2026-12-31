// What a client's channel request frame carries for a tool container
// begin.

import { channelCancel, channelOf, NONE, withChannels, type Cancels } from "../../../../../../../wire/cancel.js";
import { DecodeError, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as authorizer from "../../../../../../../shared/containers/authorizer/request/request.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as postgres from "../../../../../../../shared/containers/postgres/request/postgres.js";
import type * as call_tool from "../../../../../../../shared/mcp/call_tool/request/request.js";
import type * as close_session from "../../../../../../../shared/mcp/close_session/request/request.js";
import type * as list_resources from "../../../../../../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../../../../../../shared/mcp/list_tools/request/request.js";
import type * as notifications from "../../../../../../../shared/mcp/notifications/request/request.js";
import type * as read_resource from "../../../../../../../shared/mcp/read_resource/request/request.js";
import * as session from "../../../../../../../shared/mcp/session.js";

/**
 * What the server asks the proxy for once a tool container has begun.
 * A payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `postgres`: the server's half of a database connection, quoting the connection the proxy announced; what comes back is everything the container's driver wrote |
 * | `1` | unused |
 * | `2` | `civilization`: the server's half of a civilization connection the program opened, by the id the proxy announced; what comes back is everything the PROGRAM sends, its finish the program's socket ended |
 * | `3` | `mcp_list_tools`: what tools the container's server has |
 * | `4` | `mcp_list_resources`: what resources it has |
 * | `5` | `mcp_call_tool`: run one of its tools |
 * | `6` | `mcp_read_resource`: read one of its resources |
 * | `7` | `mcp_notifications`: everything it says on its own account, on the session named, for as long as the channel lives |
 * | `8` | unused |
 * | `9` | `mcp_close_session`: the session named, closed |
 * | `10` | `mcp_notifications_cancel`: stop a stream of notifications |
 * | `11` | `authorizer`: whether the program authorizes a request put to the civilization: the proxy asks its `POST /authorizer`, and answers once; it marks the container neither active nor inactive |
 *
 * The first two tags are the same in both begin scopes — the second
 * unused in each — so a reader of one is a reader of both. The five
 * MCP exchanges are the family's own: the caller speaking to the MCP
 * server inside, each on a channel of its own, answered by the
 * container's own server — each `Sessioned`: on the session of the
 * caller it names, which the proxy opens on its first exchange, as
 * `shared.mcp.session` states.
 *
 * The close is the last hop of the caller's close. The rules:
 *
 * 1. The proxy removes the session under the caller's `key` and closes
 *    it: its client cancelled, nothing dialled on it again, an
 *    exchange already holding the client finishing on it, and a
 *    notifications channel on it ending with its channel.
 * 2. It answers once — by a `close_session` response frame — and then
 *    the finish: `closed` once the session is removed, and `closed`
 *    for a key with no session open.
 * 3. It is not the container's activity: it marks the container
 *    neither active nor inactive.
 * 4. The caller's next exchange on the same key, if one comes, makes a
 *    new session, as a first exchange does.
 *
 * The cancel carries the number of the channel it stops, as this end
 * chose it when it opened that channel with `mcp_notifications`: a
 * `u32`, big-endian. It is that channel's cancel, as `wire/cancel.ts`
 * states one: it needs no room and never waits; the proxy acts on it
 * where it arrives, sending nothing more on the channel named but its
 * finish, and answers this one with a bare finish; a cancel naming a
 * channel already finished, or never opened, is answered with its
 * finish and changes nothing; and a client that lets go of that
 * channel's answer before its finish sends it by itself.
 */
export type Frame =
  | { readonly postgres: postgres.Postgres }
  | { readonly civilization: civilization.Civilization }
  | { readonly mcp_list_tools: session.Sessioned<list_tools.Request> }
  | { readonly mcp_list_resources: session.Sessioned<list_resources.Request> }
  | { readonly mcp_call_tool: session.Sessioned<call_tool.Request> }
  | { readonly mcp_read_resource: session.Sessioned<read_resource.Request> }
  | { readonly mcp_notifications: session.Sessioned<notifications.Request> }
  | { readonly mcp_close_session: session.Sessioned<close_session.Request> }
  | { readonly mcp_notifications_cancel: number }
  | { readonly authorizer: authorizer.Request };

const POSTGRES = 0;
const CIVILIZATION = 2;
const MCP_LIST_TOOLS = 3;
const MCP_LIST_RESOURCES = 4;
const MCP_CALL_TOOL = 5;
const MCP_READ_RESOURCE = 6;
const MCP_NOTIFICATIONS = 7;
const MCP_CLOSE_SESSION = 9;
const MCP_NOTIFICATIONS_CANCEL = 10;
const AUTHORIZER = 11;

/**
 * What the request says of cancels: its scope has none — a tool's
 * begin ends with its connection — and a stream of notifications is
 * stopped by a cancel of its own.
 */
export const CANCELS: Cancels = withChannels(NONE, [[MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL]]);

/** The tag, then the ask's own bytes; the cancel is the tag and the channel's number. */
export function encode(frame: Frame): Uint8Array {
  if ("postgres" in frame) {
    return tagged(POSTGRES, postgres.encode(frame.postgres));
  }
  if ("civilization" in frame) {
    return tagged(CIVILIZATION, civilization.encode(frame.civilization));
  }
  if ("mcp_list_tools" in frame) {
    return tagged(MCP_LIST_TOOLS, session.encode(frame.mcp_list_tools, session.listTools));
  }
  if ("mcp_list_resources" in frame) {
    return tagged(MCP_LIST_RESOURCES, session.encode(frame.mcp_list_resources, session.listResources));
  }
  if ("mcp_call_tool" in frame) {
    return tagged(MCP_CALL_TOOL, session.encode(frame.mcp_call_tool, session.callTool));
  }
  if ("mcp_read_resource" in frame) {
    return tagged(MCP_READ_RESOURCE, session.encode(frame.mcp_read_resource, session.readResource));
  }
  if ("mcp_notifications" in frame) {
    return tagged(MCP_NOTIFICATIONS, session.encode(frame.mcp_notifications, session.notificationsRequest));
  }
  if ("mcp_close_session" in frame) {
    return tagged(MCP_CLOSE_SESSION, session.encode(frame.mcp_close_session, session.closeSession));
  }
  if ("authorizer" in frame) {
    return tagged(AUTHORIZER, authorizer.encode(frame.authorizer));
  }
  return channelCancel(MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel);
}

/** An ask out of its payload; a tag that names none is `unexpected_tag`, a cancel with no channel number `body`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case POSTGRES:
      return { postgres: postgres.decode(rest) };
    case CIVILIZATION:
      return { civilization: civilization.decode(rest) };
    case MCP_LIST_TOOLS:
      return { mcp_list_tools: session.decode(rest, session.listTools) };
    case MCP_LIST_RESOURCES:
      return { mcp_list_resources: session.decode(rest, session.listResources) };
    case MCP_CALL_TOOL:
      return { mcp_call_tool: session.decode(rest, session.callTool) };
    case MCP_READ_RESOURCE:
      return { mcp_read_resource: session.decode(rest, session.readResource) };
    case MCP_NOTIFICATIONS:
      return { mcp_notifications: session.decode(rest, session.notificationsRequest) };
    case MCP_CLOSE_SESSION:
      return { mcp_close_session: session.decode(rest, session.closeSession) };
    case AUTHORIZER:
      return { authorizer: authorizer.decode(rest) };
    case MCP_NOTIFICATIONS_CANCEL: {
      const channel = channelOf(bytes);
      if (channel === undefined) {
        throw new DecodeError("body");
      }
      return { mcp_notifications_cancel: channel };
    }
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
