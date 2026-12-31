// `resources/list`, answered.

import type { z } from "zod";
import type { ListResourcesResultSchema } from "@modelcontextprotocol/core";
import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as frame from "../../../../../shared/mcp/list_resources/response/frame.js";

/** The resource list, once; or the server's MCP error. */
export const McpListResources: Answered<z.infer<typeof ListResourcesResultSchema>, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return "result" in answer ? { item: answer.result } : { refusal: answer.error };
};
