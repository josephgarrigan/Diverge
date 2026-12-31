// The answer to a tool call.

import { json, tagged } from "../../../../../../../../wire/encode.js";
import * as rmcp from "../../../../../../../../shared/mcp/rmcp.js";
import type { Frame } from "../../../../../../../../shared/mcp/call_tool/response/frame.js";

/**
 * The answer to a tool call. See `shared.mcp.call_tool.response.Frame`, the shared frame,
 * under this scope's path: the path says this scope's answer lives
 * here, and it does.
 */
export { Frame, decode } from "../../../../../../../../shared/mcp/call_tool/response/frame.js";

/** The frame as its payload: one byte — `0` for `result`, `1` for `error`, `2` for `too_large` — then that variant's JSON, or nothing. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(2);
  }
  return "error" in frame ? tagged(1, json(rmcp.ErrorDataSchema, frame.error)) : tagged(0, json(rmcp.CallToolResultSchema, frame.result));
}
