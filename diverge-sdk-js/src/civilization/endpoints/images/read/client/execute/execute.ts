// Opening the scope, and reading whether it is held.

import { decodeServerFrame } from "../../../../../../wire/frame/server.js";
import type { Handle, Scope } from "../../../../../../wire/client/index.js";
import { ExecuteHandle } from "../../../../../../provider/endpoints/images/read/client/execute/execute_handle.js";
import * as request from "../request/index.js";
import * as response from "../../server/response/index.js";

/** Why an images read did not hand back a handle. */
export type ReadErrorKind = "send" | "request" | "closed" | "frame" | "unanswered" | "misrouted" | "response" | "not_found" | "unauthorized" | "unauthorized_with_error" | "unauthorized_with_message" | "civilization";

/** What a held scope says after its first held: the provider scope's own type, which only a civilization's scope has more than the end of. */
import type * as source from "../../../../../../provider/endpoints/images/read/client/execute/execute_handle.js";
export type More = source.More;

/**
 * A read scope that did not come to be held: the machinery failing as
 * a one-answer exchange's can, or the civilization's answer that is not
 * `held` — no source it asked can supply the image, unauthorized, no
 * answer from the authorizer, unauthorized with its message, or the
 * civilization's failure, the last three's value the `cause`. The last five are what the civilization said; the rest, the absence of an answer.
 */
export class ReadError extends Error {
  /** Which. */
  readonly kind: ReadErrorKind;

  constructor(kind: ReadErrorKind, cause?: unknown) {
    super(`the images read scope was not held: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ReadError";
    this.kind = kind;
  }
}

/**
 * Open the civilization's read scope of the one image `frame` names on
 * `handle` and read the civilization's answer: the `ExecuteHandle` when it
 * is held, every ask on it answered on its own channel, its
 * `platforms` the first the civilization found and every later held and the
 * settled read by its `more`; else the `ReadError` saying why not. There is no timeout: a civilization that never
 * answers is waited on until the connection ends.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<ExecuteHandle> {
  let payload: Uint8Array;
  try {
    payload = request.encode(frame);
  } catch (cause) {
    throw new ReadError("request", cause);
  }
  let scope: Scope;
  try {
    scope = await handle.sendRequest(payload);
  } catch (cause) {
    throw new ReadError("send", cause);
  }
  const bytes = await scope.responseReceiver.next();
  if (bytes === undefined) {
    throw new ReadError("closed");
  }
  let envelope;
  try {
    envelope = decodeServerFrame(bytes);
  } catch (cause) {
    throw new ReadError("frame", cause);
  }
  switch (envelope.kind) {
    case "response":
      break;
    case "response_finish":
      throw new ReadError("unanswered");
    default:
      throw new ReadError("misrouted");
  }
  let answer: response.Frame;
  try {
    answer = response.decode(envelope.payload);
  } catch (cause) {
    throw new ReadError("response", cause);
  }
  if (answer === "settled") {
    // Never first: a civilization that held nothing says not found.
    throw new ReadError("unanswered");
  }
  if (typeof answer === "string") {
    throw new ReadError(answer);
  }
  if ("held" in answer) {
    return new ExecuteHandle(handle, scope, answer.held.platforms);
  }
  if ("unauthorized_with_error" in answer) {
    throw new ReadError("unauthorized_with_error", answer.unauthorized_with_error);
  }
  if ("unauthorized_with_message" in answer) {
    throw new ReadError("unauthorized_with_message", answer.unauthorized_with_message);
  }
  throw new ReadError("civilization", answer.error);
}
