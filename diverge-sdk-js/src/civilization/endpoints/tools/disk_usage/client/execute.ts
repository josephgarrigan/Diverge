// Performing the exchange: one request, one answer.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as one_shot from "../../../../../civilization/client/one_shot.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/**
 * Send the request and read the civilization's one answer, whichever it
 * is — the count or why there is none — as the response frame. The
 * absence of an answer is a `OneShotError`.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<response.Frame> {
  return one_shot.execute(handle, frame, request.encode, response.decode);
}
