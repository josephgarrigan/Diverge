// Opening the scope.

import type { Handle } from "../../../../../../../wire/client/handle.js";
import { open } from "../../../../../client/opening.js";
import * as request from "../request/frame.js";
import { ExecuteError } from "./error.js";
import { ExecuteHandle } from "./execute_handle.js";
import { ExecuteStream } from "./execute_stream.js";

/**
 * Watch the container's tree.
 *
 * Reads nothing before returning: the proxy's first frame is the
 * snapshot, or the error, and both are the stream's. The scope's
 * inbox is let go of, because the proxy opens no channel on a tree.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<[ExecuteStream, ExecuteHandle]> {
  const opened = await open(handle, () => request.encode(frame));
  if ("failure" in opened) {
    throw new ExecuteError(opened.failure, opened.cause);
  }
  opened.scope.requestReceiver.letGo();
  return [new ExecuteStream(opened.scope.responseReceiver), new ExecuteHandle(handle, opened.scope.scope)];
}
