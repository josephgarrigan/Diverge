// Performing the exchange: one request, the command's stream.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { Cancel } from "../../../../../civilization/client/cancel.js";
import * as stream from "../../../../../civilization/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Item>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../civilization/client/error.js";

/**
 * Send the request and hand back the command's stream — each item a
 * `response.Item`, stdout and stderr with their bytes — and the cancel
 * that kills it. Leaving the stream early lets go of it, which sends
 * its cancel: the civilization kills the command where the cancel arrives.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<[stream.ExecuteStream<response.Item>, Cancel]> {
  return stream.executeCancellable(handle, frame, request.encode, response.decode);
}
