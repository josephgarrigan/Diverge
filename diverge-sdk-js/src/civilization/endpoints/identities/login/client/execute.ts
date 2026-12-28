// Performing the exchange: one request, a stream ended at the outcome.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { Cancel } from "../../../../../civilization/client/cancel.js";
import * as stream from "../../../../../civilization/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Frame>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../civilization/client/error.js";

/**
 * Send the request and hand back the stream of answers — `pending`,
 * then the outcome — and the cancel that ends the login before it: one
 * channel request on the scope, after which the civilization writes nothing
 * and finishes the scope.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<[stream.ExecuteStream<response.Frame>, Cancel]> {
  return stream.executeCancellable(handle, frame, request.encode, response.decode);
}
