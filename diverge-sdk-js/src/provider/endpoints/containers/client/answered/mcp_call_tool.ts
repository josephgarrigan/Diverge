// `tools/call`, answered.

import type { z } from "zod";
import type { CallToolResultSchema } from "@modelcontextprotocol/core";
import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as frame from "../../../../../shared/mcp/call_tool/response/frame.js";

/** The tool's result, once; or the server's MCP error. */
export const McpCallTool: Answered<z.infer<typeof CallToolResultSchema>, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return "result" in answer ? { item: answer.result } : { refusal: answer.error };
};
