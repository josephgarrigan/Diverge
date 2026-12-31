// A session's close, answered.

import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import * as frame from "../../../../../shared/mcp/close_session/response/frame.js";

/** The session closed, once; or the MCP error that kept it open. */
export const McpCloseSession: Answered<void, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return "too_large";
  }
  return answer === "closed" ? { item: undefined } : { refusal: answer.error };
};
