// The container's tool calls outward, to the caller's MCP servers.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { z } from "zod";
import { EncodeError, json, tagged } from "../../../../../wire/encode.js";
import type { McpServer } from "../../../../client/mcp_server.js";
import type * as call_tool from "../../../../../shared/mcp/call_tool/request/request.js";
import type * as list_resources from "../../../../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../../../../shared/mcp/list_tools/request/request.js";
import type * as read_resource from "../../../../../shared/mcp/read_resource/request/request.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as rmcp from "../../../../../shared/mcp/rmcp.js";
import { finish, respond } from "./send.js";

/** Tag of a result, or a notification. */
const RESULT = 0;
/** Tag of the server's error. */
const ERROR = 1;
/** Tag of the word that what there was to answer with is over the limit. */
const TOO_LARGE = 2;

/** A thrown value as an MCP internal error. */
function internal(error: unknown): ErrorData {
  return { code: -32603, message: error instanceof Error ? error.message : String(error) };
}

/**
 * The five exchanges' answer frames, as their bytes: the tag, then
 * the variant's JSON, written by `schema` in rmcp's members and order.
 * A result the schema refuses — one rmcp could not hold — is answered
 * as an internal error, as the Rust answers one it cannot read.
 */
function answer(frame: { readonly result: unknown } | { readonly notification: unknown } | { readonly error: ErrorData } | "too_large", schema: z.ZodType): Uint8Array | undefined {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  try {
    if ("error" in frame) {
      return tagged(ERROR, json(rmcp.ErrorDataSchema, frame.error));
    }
    try {
      return tagged(RESULT, json(schema, "result" in frame ? frame.result : frame.notification));
    } catch (error) {
      if (error instanceof EncodeError) {
        return tagged(ERROR, json(rmcp.ErrorDataSchema, internal(error)));
      }
      throw error;
    }
  } catch {
    return undefined;
  }
}

/** One frame — the result, or the server's error — then the finish. A server that throws answers an internal error. */
async function once(handle: Handle, scope: number, channel: number, schema: z.ZodType, call: () => Promise<{ readonly result: unknown } | { readonly error: ErrorData } | "too_large">): Promise<void> {
  let frame;
  try {
    frame = await call();
  } catch (error) {
    frame = { error: internal(error) };
  }
  await respond(handle, scope, channel, answer(frame, schema));
  await finish(handle, scope, channel);
}

/** `tools/list`: one frame, then the finish. */
export function listTools(handle: Handle, scope: number, channel: number, params: list_tools.Request, server: McpServer): Promise<void> {
  return once(handle, scope, channel, rmcp.ListToolsResultSchema, () => server.listTools(params));
}

/** `resources/list`: one frame, then the finish. */
export function listResources(handle: Handle, scope: number, channel: number, params: list_resources.Request, server: McpServer): Promise<void> {
  return once(handle, scope, channel, rmcp.ListResourcesResultSchema, () => server.listResources(params));
}

/** `tools/call`: one frame, then the finish. */
export function callTool(handle: Handle, scope: number, channel: number, params: call_tool.Request, server: McpServer): Promise<void> {
  return once(handle, scope, channel, rmcp.CallToolResultSchema, () => server.callTool(params));
}

/** `resources/read`: one frame, then the finish. */
export function readResource(handle: Handle, scope: number, channel: number, params: read_resource.Request, server: McpServer): Promise<void> {
  return once(handle, scope, channel, rmcp.ReadResourceResultSchema, () => server.readResource(params));
}

/**
 * One frame per notification for as long as the servers speak and the
 * scope is open; an error is the last frame; then the finish. A send
 * that fails — the scope ended — stops it, and the servers' stream is
 * let go of.
 */
export async function notifications(handle: Handle, scope: number, channel: number, server: McpServer): Promise<void> {
  const stream = await server.notifications();
  for await (const frame of stream) {
    await respond(handle, scope, channel, answer(frame, rmcp.NotificationSchema));
    if (frame !== "too_large" && "error" in frame) {
      break;
    }
  }
  await finish(handle, scope, channel);
}
