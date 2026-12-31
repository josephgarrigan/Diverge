// What a client's channel request frame carries for a tool container
// run.

import { DecodeError, valueOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { channelCancel, channelOf, scope, withChannels, type Cancels } from "../../../../../../../wire/cancel.js";
import * as authorizer from "../../../../../../../shared/containers/authorizer/request/request.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as exec from "../../../../../../../shared/containers/exec/request/request.js";
import { Request as FrontendRequest } from "../../../../../../../shared/containers/frontend/request/request.js";
import * as postgres from "../../../../../../../shared/containers/postgres/request/postgres.js";
import * as read from "../../../../../../../shared/containers/read/request/request.js";
import * as open from "../../../../../../../shared/containers/terminal/open/open.js";
import * as session from "../../../../../../../shared/containers/terminal/session.js";
import * as transfer from "../../../../../../../shared/containers/transfer/request/request.js";
import * as write_path from "../../../../../../../shared/containers/write_path/request/request.js";
import * as sessioned from "../../../../../../../shared/mcp/session.js";
import type * as call_tool from "../../../../../../../shared/mcp/call_tool/request/request.js";
import type * as close_session from "../../../../../../../shared/mcp/close_session/request/request.js";
import type * as list_resources from "../../../../../../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../../../../../../shared/mcp/list_tools/request/request.js";
import type * as notifications from "../../../../../../../shared/mcp/notifications/request/request.js";
import type * as read_resource from "../../../../../../../shared/mcp/read_resource/request/request.js";

/**
 * What a caller asks a provider for while a tool container runs. A
 * payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `cancel`: the scope's cancel; stop the container. Answered with a bare finish, then the scope's finish |
 * | `1` | `filetree`: the container's filesystem, watched; a snapshot, then every change |
 * | `2` | `read`: one file, read out of the container |
 * | `3` | `write`: one file, written into the container; the provider asks for the content on a channel of its own |
 * | `4` | `transfer`: one file, copied into another container the caller runs |
 * | `5` | `postgres`: the caller's half of a database connection |
 * | `6` | unused |
 * | `7` | `civilization`: the caller's half of a civilization connection the container's program opened |
 * | `8`–`12` | `mcp_list_tools`, `mcp_list_resources`, `mcp_call_tool`, `mcp_read_resource`, `mcp_notifications`: the five MCP exchanges into the container's server, each `Sessioned` |
 * | `13` | unused |
 * | `14` | unused |
 * | `15` | `exec`: one command, its output streamed |
 * | `16`–`20` | `terminal_open`, `terminal_attach`, `terminal_stdin`, `terminal_resize`, `terminal_close`: a terminal the provider holds |
 * | `21` | `frontend`: a request to the program's frontend; its body asked for by write id |
 * | `22` | `mcp_close_session`: a caller's MCP session closed |
 * | `23` | `api`: a request to the program's API; its body asked for by write id |
 * | `24`–`32` | the channel cancels: `filetree_cancel`, `read_cancel`, `exec_cancel`, `terminal_detach`, `frontend_cancel`, `api_cancel`, `mcp_notifications_cancel`, `write_cancel`, `transfer_cancel` — each the tag and the number of the channel it stops, a `u32` big-endian; it needs no room, is acted on where it arrives, and is answered with a bare finish |
 * | `33` | `memory_usage`: how much memory the container is using; one `usage` answer |
 * | `34` | `disk_usage`: how much of its own disk the container is using; one `usage` answer |
 * | `35` | `authorizer`: whether the program authorizes a request put to the civilization; one answer (see `shared.containers.authorizer`) |
 *
 * The first seven tags are the same in every container scope. All of
 * them but the first reach INTO the container, which is the thing a
 * caller cannot dial: it runs on the provider, and that is why these
 * channels open outward from the client.
 */
export type Frame =
  | "cancel"
  | "filetree"
  | { readonly read: read.Request }
  | { readonly write: write_path.Request }
  | { readonly transfer: transfer.Request }
  | { readonly postgres: postgres.Postgres }
  | { readonly civilization: civilization.Civilization }
  | { readonly mcp_list_tools: sessioned.Sessioned<list_tools.Request> }
  | { readonly mcp_list_resources: sessioned.Sessioned<list_resources.Request> }
  | { readonly mcp_call_tool: sessioned.Sessioned<call_tool.Request> }
  | { readonly mcp_read_resource: sessioned.Sessioned<read_resource.Request> }
  | { readonly mcp_notifications: sessioned.Sessioned<notifications.Request> }
  | { readonly exec: exec.Request }
  | { readonly terminal_open: open.Open }
  | { readonly terminal_attach: session.Id }
  | { readonly terminal_stdin: session.Stdin }
  | { readonly terminal_resize: session.Resize }
  | { readonly terminal_close: session.Id }
  | { readonly frontend: FrontendRequest }
  | { readonly mcp_close_session: sessioned.Sessioned<close_session.Request> }
  | { readonly api: FrontendRequest }
  | { readonly filetree_cancel: number }
  | { readonly read_cancel: number }
  | { readonly exec_cancel: number }
  | { readonly terminal_detach: number }
  | { readonly frontend_cancel: number }
  | { readonly api_cancel: number }
  | { readonly mcp_notifications_cancel: number }
  | { readonly write_cancel: number }
  | { readonly transfer_cancel: number }
  | { readonly authorizer: authorizer.Request }
  | "memory_usage"
  | "disk_usage";

const CANCEL = 0;
const FILETREE = 1;
const READ = 2;
const WRITE = 3;
const TRANSFER = 4;
const POSTGRES = 5;
const CIVILIZATION = 7;
const MCP_LIST_TOOLS = 8;
const MCP_LIST_RESOURCES = 9;
const MCP_CALL_TOOL = 10;
const MCP_READ_RESOURCE = 11;
const MCP_NOTIFICATIONS = 12;
const EXEC = 15;
const TERMINAL_OPEN = 16;
const TERMINAL_ATTACH = 17;
const TERMINAL_STDIN = 18;
const TERMINAL_RESIZE = 19;
const TERMINAL_CLOSE = 20;
const FRONTEND = 21;
const MCP_CLOSE_SESSION = 22;
const API = 23;
const FILETREE_CANCEL = 24;
const READ_CANCEL = 25;
const EXEC_CANCEL = 26;
const TERMINAL_DETACH = 27;
const FRONTEND_CANCEL = 28;
const API_CANCEL = 29;
const MCP_NOTIFICATIONS_CANCEL = 30;
const WRITE_CANCEL = 31;
const TRANSFER_CANCEL = 32;
const MEMORY_USAGE = 33;
const DISK_USAGE = 34;
const AUTHORIZER = 35;

/**
 * What the request says of cancels (see `wire/cancel.ts`): `cancel`
 * ends its scope, and each of these channels is stopped by a cancel of
 * its own — a write, a transfer, a file tree, a read, a command, a
 * terminal's output, opened or attached, a frontend request, an API
 * request, and a stream of notifications.
 */
export const CANCELS: Cancels = withChannels(scope(CANCEL), [
  [WRITE, WRITE_CANCEL],
  [TRANSFER, TRANSFER_CANCEL],
  [FILETREE, FILETREE_CANCEL],
  [READ, READ_CANCEL],
  [EXEC, EXEC_CANCEL],
  [TERMINAL_OPEN, TERMINAL_DETACH],
  [TERMINAL_ATTACH, TERMINAL_DETACH],
  [FRONTEND, FRONTEND_CANCEL],
  [API, API_CANCEL],
  [MCP_NOTIFICATIONS, MCP_NOTIFICATIONS_CANCEL],
]);

/** One byte of tag, then the variant's own bytes; the bare words are the tag alone, a channel's cancel the tag and the channel's number. */
export function encode(frame: Frame): Uint8Array {
  switch (frame) {
    case "cancel":
      return Uint8Array.of(CANCEL);
    case "filetree":
      return Uint8Array.of(FILETREE);
    case "memory_usage":
      return Uint8Array.of(MEMORY_USAGE);
    case "disk_usage":
      return Uint8Array.of(DISK_USAGE);
  }
  if ("read" in frame) return tagged(READ, read.encode(frame.read));
  if ("write" in frame) return tagged(WRITE, write_path.encode(frame.write));
  if ("transfer" in frame) return tagged(TRANSFER, transfer.encode(frame.transfer));
  if ("postgres" in frame) return tagged(POSTGRES, postgres.encode(frame.postgres));
  if ("civilization" in frame) return tagged(CIVILIZATION, civilization.encode(frame.civilization));
  if ("mcp_list_tools" in frame) return tagged(MCP_LIST_TOOLS, sessioned.encode(frame.mcp_list_tools, sessioned.listTools));
  if ("mcp_list_resources" in frame) return tagged(MCP_LIST_RESOURCES, sessioned.encode(frame.mcp_list_resources, sessioned.listResources));
  if ("mcp_call_tool" in frame) return tagged(MCP_CALL_TOOL, sessioned.encode(frame.mcp_call_tool, sessioned.callTool));
  if ("mcp_read_resource" in frame) return tagged(MCP_READ_RESOURCE, sessioned.encode(frame.mcp_read_resource, sessioned.readResource));
  if ("mcp_notifications" in frame) return tagged(MCP_NOTIFICATIONS, sessioned.encode(frame.mcp_notifications, sessioned.notificationsRequest));
  if ("exec" in frame) return tagged(EXEC, exec.encode(frame.exec));
  if ("terminal_open" in frame) return tagged(TERMINAL_OPEN, open.encode(frame.terminal_open));
  if ("terminal_attach" in frame) return tagged(TERMINAL_ATTACH, json(session.Id, frame.terminal_attach));
  if ("terminal_stdin" in frame) return tagged(TERMINAL_STDIN, session.encodeStdin(frame.terminal_stdin));
  if ("terminal_resize" in frame) return tagged(TERMINAL_RESIZE, json(session.Resize, frame.terminal_resize));
  if ("terminal_close" in frame) return tagged(TERMINAL_CLOSE, json(session.Id, frame.terminal_close));
  if ("frontend" in frame) return tagged(FRONTEND, json(FrontendRequest, frame.frontend));
  if ("mcp_close_session" in frame) return tagged(MCP_CLOSE_SESSION, sessioned.encode(frame.mcp_close_session, sessioned.closeSession));
  if ("api" in frame) return tagged(API, json(FrontendRequest, frame.api));
  if ("authorizer" in frame) return tagged(AUTHORIZER, authorizer.encode(frame.authorizer));
  if ("filetree_cancel" in frame) return channelCancel(FILETREE_CANCEL, frame.filetree_cancel);
  if ("read_cancel" in frame) return channelCancel(READ_CANCEL, frame.read_cancel);
  if ("exec_cancel" in frame) return channelCancel(EXEC_CANCEL, frame.exec_cancel);
  if ("terminal_detach" in frame) return channelCancel(TERMINAL_DETACH, frame.terminal_detach);
  if ("frontend_cancel" in frame) return channelCancel(FRONTEND_CANCEL, frame.frontend_cancel);
  if ("api_cancel" in frame) return channelCancel(API_CANCEL, frame.api_cancel);
  if ("mcp_notifications_cancel" in frame) return channelCancel(MCP_NOTIFICATIONS_CANCEL, frame.mcp_notifications_cancel);
  if ("write_cancel" in frame) return channelCancel(WRITE_CANCEL, frame.write_cancel);
  return channelCancel(TRANSFER_CANCEL, frame.transfer_cancel);
}

/** The body parsed by `parse`, a failure the `body` `DecodeError`. */
function body<T>(parse: () => T): T {
  try {
    return parse();
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
}

/** A channel's cancel: the number after its tag; one too short to hold one is the `body` `DecodeError`. */
function cancelled(bytes: Uint8Array): number {
  const channel = channelOf(bytes);
  if (channel === undefined) {
    throw new DecodeError("body");
  }
  return channel;
}

/** The frame out of its payload: an empty one, a tag that is none of these, or a body that does not read is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case CANCEL:
      return "cancel";
    case FILETREE:
      return "filetree";
    case READ:
      return { read: body(() => read.decode(rest)) };
    case WRITE:
      return { write: body(() => write_path.decode(rest)) };
    case TRANSFER:
      return { transfer: body(() => transfer.decode(rest)) };
    case POSTGRES:
      return { postgres: body(() => postgres.decode(rest)) };
    case CIVILIZATION:
      return { civilization: body(() => civilization.decode(rest)) };
    case MCP_LIST_TOOLS:
      return { mcp_list_tools: body(() => sessioned.decode(rest, sessioned.listTools)) };
    case MCP_LIST_RESOURCES:
      return { mcp_list_resources: body(() => sessioned.decode(rest, sessioned.listResources)) };
    case MCP_CALL_TOOL:
      return { mcp_call_tool: body(() => sessioned.decode(rest, sessioned.callTool)) };
    case MCP_READ_RESOURCE:
      return { mcp_read_resource: body(() => sessioned.decode(rest, sessioned.readResource)) };
    case MCP_NOTIFICATIONS:
      return { mcp_notifications: body(() => sessioned.decode(rest, sessioned.notificationsRequest)) };
    case EXEC:
      return { exec: body(() => exec.decode(rest)) };
    case TERMINAL_OPEN:
      return { terminal_open: body(() => open.decode(rest)) };
    case TERMINAL_ATTACH:
      return { terminal_attach: body(() => session.Id.parse(valueOf(rest))) };
    case TERMINAL_STDIN:
      return { terminal_stdin: body(() => session.decodeStdin(rest)) };
    case TERMINAL_RESIZE:
      return { terminal_resize: body(() => session.Resize.parse(valueOf(rest))) };
    case TERMINAL_CLOSE:
      return { terminal_close: body(() => session.Id.parse(valueOf(rest))) };
    case FRONTEND:
      return { frontend: body(() => FrontendRequest.parse(valueOf(rest))) };
    case MCP_CLOSE_SESSION:
      return { mcp_close_session: body(() => sessioned.decode(rest, sessioned.closeSession)) };
    case API:
      return { api: body(() => FrontendRequest.parse(valueOf(rest))) };
    case FILETREE_CANCEL:
      return { filetree_cancel: cancelled(bytes) };
    case READ_CANCEL:
      return { read_cancel: cancelled(bytes) };
    case EXEC_CANCEL:
      return { exec_cancel: cancelled(bytes) };
    case TERMINAL_DETACH:
      return { terminal_detach: cancelled(bytes) };
    case FRONTEND_CANCEL:
      return { frontend_cancel: cancelled(bytes) };
    case API_CANCEL:
      return { api_cancel: cancelled(bytes) };
    case MCP_NOTIFICATIONS_CANCEL:
      return { mcp_notifications_cancel: cancelled(bytes) };
    case WRITE_CANCEL:
      return { write_cancel: cancelled(bytes) };
    case TRANSFER_CANCEL:
      return { transfer_cancel: cancelled(bytes) };
    case MEMORY_USAGE:
      return "memory_usage";
    case DISK_USAGE:
      return "disk_usage";
    case AUTHORIZER:
      return { authorizer: body(() => authorizer.decode(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
