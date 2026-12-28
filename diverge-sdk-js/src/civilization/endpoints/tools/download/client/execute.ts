// Performing the exchange: one request, the files streamed out.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as stream from "../../../../../civilization/client/stream.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Item>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../civilization/client/error.js";

/** One response of the download, its chunk with its bytes: the response's own `Item`. */
export type Item = response.Item;

/**
 * Open the download and hand back its stream, without reading
 * anything: the civilization's first frame is the stream's, each item a
 * chunk with its bytes or one of the answers, and the finish ends
 * it. A finish with nothing before it is a directory with no file.
 * Leaving the stream before its finish, or `close()`, sends its
 * cancel: the civilization stops it where the cancel arrives.
 */
export function execute(handle: Handle, frame: request.Frame): Promise<stream.ExecuteStream<response.Item>> {
  return stream.execute(handle, frame, request.encode, response.decode);
}
