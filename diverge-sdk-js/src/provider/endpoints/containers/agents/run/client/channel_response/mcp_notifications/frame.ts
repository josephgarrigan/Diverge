// A notification, as they come.

import { json, tagged } from "../../../../../../../../wire/encode.js";
import * as rmcp from "../../../../../../../../shared/mcp/rmcp.js";
import type { Frame } from "../../../../../../../../shared/mcp/notifications/response/frame.js";

/**
 * A notification, as they come. See `shared.mcp.notifications.response.Frame`, the shared frame,
 * under this scope's path: the path says this scope's answer lives
 * here, and it does.
 */
export { Frame, decode } from "../../../../../../../../shared/mcp/notifications/response/frame.js";

/** The frame as its payload: one byte — `0` for `notification`, `1` for `error`, `2` for `too_large` — then that variant's JSON, or nothing. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(2);
  }
  return "error" in frame ? tagged(1, json(rmcp.ErrorDataSchema, frame.error)) : tagged(0, json(rmcp.NotificationSchema, frame.notification));
}
