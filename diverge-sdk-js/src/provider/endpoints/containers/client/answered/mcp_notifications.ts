// The servers' notifications, streamed.

import type { z } from "zod";
import type { Answered } from "../answered.js";
import type { ErrorData } from "../../../../../shared/mcp/error_data.js";
import type { Notification } from "../../../../../shared/mcp/notifications/response/notification.js";
import * as frame from "../../../../../shared/mcp/notifications/response/frame.js";

/**
 * One notification per frame for as long as the channel lives; an MCP
 * error is the last thing said. `null` is one over `MAX_VALUE_SIZE`,
 * which was not sent; the stream goes on.
 */
export const McpNotifications: Answered<z.infer<typeof Notification> | null, ErrorData> = (payload) => {
  const answer = frame.decode(payload);
  if (answer === "too_large") {
    return { item: null };
  }
  return "notification" in answer ? { item: answer.notification } : { refusal: answer.error };
};
