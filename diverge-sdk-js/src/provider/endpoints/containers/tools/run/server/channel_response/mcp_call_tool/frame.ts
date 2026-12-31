// The container's server's word on `mcp_call_tool`: the answer to a tool call —
// `shared.mcp.call_tool`'s response frame.

import { json, tagged } from "../../../../../../../../wire/encode.js";
import * as rmcp from "../../../../../../../../shared/mcp/rmcp.js";
import type { Frame } from "../../../../../../../../shared/mcp/call_tool/response/frame.js";

export { Frame, decode } from "../../../../../../../../shared/mcp/call_tool/response/frame.js";

/** Tag of the `result`. */
const RESULT = 0;
/** Tag of the server's `error`. */
const ERROR = 1;

/** The tag, then the variant's JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(2);
  }
  return "error" in frame ? tagged(ERROR, json(rmcp.ErrorDataSchema, frame.error)) : tagged(RESULT, json(rmcp.CallToolResultSchema, frame.result));
}
