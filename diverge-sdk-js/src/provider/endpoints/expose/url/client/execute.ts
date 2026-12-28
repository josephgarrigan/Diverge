// Asking for the base URL.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as one_shot from "../../../../../civilization/client/one_shot.js";
import { OneShotError, type OneShotErrorKind } from "../../../../../civilization/client/error.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** Why no base URL came back: the one-answer kinds, and the refusal. */
export type ExecuteErrorKind = OneShotErrorKind | "unsupported";

/**
 * An expose url that did not produce a base URL: the exchange getting
 * no answer, as `OneShotError` says, or `unsupported` — the provider
 * does not expose, the protocol's defined refusal.
 */
export class ExecuteError extends Error {
  /** Which. */
  readonly kind: ExecuteErrorKind;

  constructor(kind: ExecuteErrorKind, cause?: unknown) {
    super(`no base URL: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ExecuteError";
    this.kind = kind;
  }
}

/**
 * Ask the provider for the base URL of this connection's identity.
 * The scope's first frame decides: the base URL, the refusal of a
 * provider that does not expose, or a finish with nothing before it.
 * The finish that follows the answer is not read.
 */
export async function execute(handle: Handle): Promise<string> {
  let frame: response.Frame;
  try {
    frame = await one_shot.execute(handle, {}, request.encode, response.decode);
  } catch (error) {
    throw error instanceof OneShotError ? new ExecuteError(error.kind, error) : error;
  }
  if (frame === "unsupported") {
    throw new ExecuteError("unsupported");
  }
  return frame.url.url;
}
