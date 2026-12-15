// Performing the exchange: one request, the tree and its changes streamed.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { Cancel } from "../../../../../daemon/client/cancel.js";
import * as stream from "../../../../../daemon/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the daemon's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Frame>;

/** Why the scope did not open: `daemon.client.OpenError`. */
export { OpenError } from "../../../../../daemon/client/error.js";

/**
 * Send the request and hand back the stream of frames — the snapshot
 * first, then every change, each a `shared.filetree.response.Frame`
 * for `Root.update` — and the cancel that ends it: one channel
 * request on the scope, after which the daemon finishes the scope.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<[stream.ExecuteStream<response.Frame>, Cancel]> {
  return stream.executeCancellable(handle, frame, request.encode, response.decode);
}
