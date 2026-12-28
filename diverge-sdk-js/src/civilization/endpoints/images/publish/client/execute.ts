// Performing the exchange: one request, and what the publish says.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as stream from "../../../../../civilization/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Frame>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../civilization/client/error.js";

/**
 * Send the request and hand back the stream of its answers: what
 * happened as it happened — blobs pulled, platforms added, the image
 * merged, blobs the registry took — then the one answer that ends it,
 * then the civilization's finish.
 * Leaving the stream before its finish, or `close()`, sends its
 * cancel: the civilization stops it where the cancel arrives.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<stream.ExecuteStream<response.Frame>> {
  return stream.execute(handle, frame, request.encode, response.decode);
}
