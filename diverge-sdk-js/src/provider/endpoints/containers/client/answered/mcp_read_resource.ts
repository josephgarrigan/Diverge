// `resources/read`, answered.

import type { z } from "zod";
import type { ReadResourceResultSchema } from "@modelcontextprotocol/core";
import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as frame from "../../../../../shared/mcp/read_resource/response/frame.js";

/** The resource's contents, once; or the server's MCP error. */
export const McpReadResource: Answered<z.infer<typeof ReadResourceResultSchema>, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return "result" in answer ? { item: answer.result } : { refusal: answer.error };
};
