// Opening the scope, and hearing that it has begun.

import type { Handle } from "../../../../../../../wire/client/handle.js";
import { Asks } from "../../../../../client/asks.js";
import { fromTools, type Ask } from "../../../../../client/ask.js";
import { first, open } from "../../../../../client/opening.js";
import * as request from "../request/frame.js";
import * as channel_request from "../../server/channel_request/frame.js";
import * as response from "../../server/response/index.js";
import { ExecuteError } from "./error.js";
import { Events } from "./events.js";
import { ExecuteHandle } from "./execute_handle.js";

/**
 * Begin the server's work on a tool container: open the scope carrying
 * the arguments, the template the container is made from, which
 * record of it the container is, and the image it runs — the `image`
 * of the run request the server is serving — and wait for the proxy to
 * say it has begun.
 *
 * Reads exactly one frame off the main stream before returning,
 * because nothing may be opened on the scope before its `begun`: a
 * refusal is `refused`, the container's server's own words; a finish
 * first is `unanswered`; a word about activity first is a proxy out of
 * order, `misrouted`. The main stream then carries the proxy's two
 * words about the container's activity, which the `Events` hand out,
 * and its end is how theirs is heard. What comes back is the handle,
 * the asks the proxy will open, the events, and the name the container's
 * MCP server gives itself.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<[ExecuteHandle, Asks<Ask>, Events, response.Registered]> {
  const opened = await open(handle, () => request.encode(frame));
  if ("failure" in opened) {
    throw new ExecuteError(opened.failure, opened.cause);
  }
  const { scope } = opened;
  const answer = await first(scope.responseReceiver);
  if ("failure" in answer) {
    scope.requestReceiver.letGo();
    scope.responseReceiver.letGo();
    throw new ExecuteError(answer.failure, answer.cause);
  }
  let begun: response.Frame;
  try {
    begun = response.decode(answer.payload);
  } catch (cause) {
    scope.requestReceiver.letGo();
    scope.responseReceiver.letGo();
    throw new ExecuteError("response", cause);
  }
  if (typeof begun === "object" && "begun" in begun) {
    return [new ExecuteHandle(handle, scope.scope), new Asks(scope.requestReceiver, decodeAsk), new Events(scope.responseReceiver), begun.begun];
  }
  scope.requestReceiver.letGo();
  scope.responseReceiver.letGo();
  if (begun === "too_large") {
    throw new ExecuteError("too_large");
  }
  if (typeof begun === "object") {
    throw new ExecuteError("refused", undefined, begun.error);
  }
  // No exchange is in flight before `begun`.
  throw new ExecuteError("misrouted");
}

/** This family's asks, decoded into the shared form. */
function decodeAsk(payload: Uint8Array): Ask | undefined {
  try {
    return fromTools(channel_request.decode(payload));
  } catch {
    return undefined;
  }
}
