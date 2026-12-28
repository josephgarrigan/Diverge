// Performing the exchange: one request, one answer.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as one_shot from "../../../../../civilization/client/one_shot.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/**
 * Send the request and read the civilization's one answer, whichever it
 * is — an answer or a refusal — as the response frame. The absence of an answer is
 * a `OneShotError`.
 *
 * `signal` gives the request up before its answer: it is let go of,
 * which sends its cancel, and the civilization stops it where the cancel
 * arrives; the promise rejects with the signal's reason.
 */
export function execute(handle: Handle, frame: request.Frame, signal?: AbortSignal): Promise<response.Frame> {
  return one_shot.execute(handle, frame, request.encode, response.decode, signal);
}
