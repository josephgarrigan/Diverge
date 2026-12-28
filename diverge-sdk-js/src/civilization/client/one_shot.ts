// One request, one answer.

import type { Decode, Encode } from "../../wire/index.js";
import { decodeServerFrame } from "../../wire/frame/server.js";
import type { Handle, Scope } from "../../wire/client/index.js";
import { OneShotError, OpenError } from "./error.js";

/** A one-answer exchange that produced no answer: `OneShotError`, under the name the Rust gives it here. */
export { OneShotError as Error } from "./error.js";

/**
 * Encode `request` and open a scope with it. The two ways this
 * fails are the request not encoding and the frame not sending.
 */
export async function open<Q>(handle: Handle, request: Q, encode: Encode<Q>): Promise<Scope> {
  let payload: Uint8Array;
  try {
    payload = encode(request);
  } catch (cause) {
    throw new OpenError("request", cause);
  }
  try {
    return await handle.sendRequest(payload);
  } catch (cause) {
    throw new OpenError("send", cause);
  }
}

/**
 * Send `request` and read its one answer: the response frame,
 * whichever answer it is. The scope's finish follows and is not
 * waited for; the civilization opens no channel on a one-answer scope, so
 * the scope's requests are never read.
 *
 * `signal`, for a request that has a cancel — a transfer — is the caller giving
 * it up before its answer: the request is let go of, which sends its cancel
 * (see `wire/cancel.ts`), and this rejects with the signal's reason. A request
 * with no cancel is let go of the same, and its answer is discarded where it
 * lands.
 */
export async function execute<Q, A>(handle: Handle, request: Q, encode: Encode<Q>, decode: Decode<A>, signal?: AbortSignal): Promise<A> {
  let scope: Scope;
  try {
    scope = await open(handle, request, encode);
  } catch (error) {
    throw new OneShotError(error instanceof OpenError ? error.kind : "send", error);
  }
  return answer(scope, decode, signal);
}

/**
 * The one answer on `scope`, read and decoded. `signal` aborted
 * before it lets go of the scope, which sends its cancel where it has
 * one, and rejects with the signal's reason.
 */
export async function answer<A>(scope: Scope, decode: Decode<A>, signal?: AbortSignal): Promise<A> {
  // One frame is the answer. The scope's requests are read by nobody,
  // and the finish that follows the answer is taken and let go of: once
  // answered, nothing is left to stop.
  scope.requestReceiver.letGo();
  const giveUp = () => scope.responseReceiver.letGo();
  if (signal?.aborted === true) {
    giveUp();
    throw signal.reason;
  }
  signal?.addEventListener("abort", giveUp, { once: true });
  let bytes: Uint8Array | undefined;
  try {
    bytes = await scope.responseReceiver.next();
  } finally {
    signal?.removeEventListener("abort", giveUp);
  }
  // Read again: the signal may have aborted while the answer was awaited.
  if (bytes === undefined && aborted(signal)) {
    throw signal.reason;
  }
  scope.responseReceiver.disarm();
  if (bytes === undefined) {
    throw new OneShotError("closed");
  }
  let frame;
  try {
    frame = decodeServerFrame(bytes);
  } catch (cause) {
    throw new OneShotError("frame", cause);
  }
  switch (frame.kind) {
    case "response":
      try {
        return decode(frame.payload);
      } catch (cause) {
        throw new OneShotError("response", cause);
      }
    case "response_finish":
      throw new OneShotError("unanswered");
    default:
      throw new OneShotError("misrouted");
  }
}

/** Whether `signal` has aborted, read now and not narrowed from an earlier read. */
function aborted(signal: AbortSignal | undefined): signal is AbortSignal {
  return signal?.aborted === true;
}
