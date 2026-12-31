// Opening the scope, and hearing that it has begun.

import type { Handle } from "../../../../../../../wire/client/handle.js";
import { Asks } from "../../../../../client/asks.js";
import { fromAgents, type Ask } from "../../../../../client/ask.js";
import { first, open } from "../../../../../client/opening.js";
import * as request from "../request/frame.js";
import * as channel_request from "../../server/channel_request/frame.js";
import * as response from "../../server/response/index.js";
import { Chunks } from "./chunks.js";
import { ExecuteError } from "./error.js";
import { ExecuteHandle } from "./execute_handle.js";

/**
 * Begin the server's work on an agent container: open the scope
 * carrying the arguments, the template the container is made from,
 * which record of it the container is, and the image it runs — the
 * `image` of the run request the server is serving — and wait for the
 * proxy to say it has begun.
 *
 * Reads exactly one frame off the main stream before returning,
 * because nothing may be opened on the scope before its `begun`: a
 * refusal is `refused`, the container's server's own words; a finish
 * first is `unanswered`; a chunk or a loop's word first is a proxy
 * out of order, `misrouted`. What comes back is the handle, the asks
 * the proxy will open and the conversation.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<[ExecuteHandle, Asks<Ask>, Chunks]> {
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
  if (begun === "begun") {
    return [new ExecuteHandle(handle, scope.scope), new Asks(scope.requestReceiver, decodeAsk), new Chunks(scope.responseReceiver)];
  }
  scope.requestReceiver.letGo();
  scope.responseReceiver.letGo();
  if (begun === "too_large") {
    throw new ExecuteError("too_large");
  }
  if (typeof begun === "object" && "error" in begun) {
    throw new ExecuteError("refused", undefined, begun.error);
  }
  // The agent speaks only after `begun`, and no loop runs before it.
  throw new ExecuteError("misrouted");
}

/** This family's asks, decoded into the shared form. */
function decodeAsk(payload: Uint8Array): Ask | undefined {
  try {
    return fromAgents(channel_request.decode(payload));
  } catch {
    return undefined;
  }
}
