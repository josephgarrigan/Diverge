// `tools/list`, answered.

import type { z } from "zod";
import type { ListToolsResultSchema } from "@modelcontextprotocol/core";
import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as frame from "../../../../../shared/mcp/list_tools/response/frame.js";

/** The tool list, once; or the server's MCP error. */
export const McpListTools: Answered<z.infer<typeof ListToolsResultSchema>, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return "result" in answer ? { item: answer.result } : { refusal: answer.error };
};
