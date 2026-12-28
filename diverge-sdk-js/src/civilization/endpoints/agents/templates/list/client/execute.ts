// Performing the exchange: one request, a stream kept open.

import type { Handle } from "../../../../../../wire/client/handle.js";
import type { Cancel } from "../../../../../../civilization/client/cancel.js";
import * as stream from "../../../../../../civilization/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Frame>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../../civilization/client/error.js";

/**
 * Send the request and hand back the stream of agent templates — each added,
 * then `listed`, then every change — and the cancel that ends it:
 * one channel request on the scope, after which the civilization finishes
 * the scope and what was sent before stands.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<[stream.ExecuteStream<response.Frame>, Cancel]> {
  return stream.executeCancellable(handle, frame, request.encode, response.decode);
}
