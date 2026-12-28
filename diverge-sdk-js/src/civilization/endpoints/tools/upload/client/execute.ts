// Performing the exchange: one request, every file's content on the
// channels the civilization opens, one answer.

import type { Handle } from "../../../../../wire/client/handle.js";
import * as upload from "../../../../../civilization/client/upload.js";
import * as request from "./request/index.js";
import * as channel_request from "../server/channel_request/index.js";
import * as response from "../server/response/index.js";

/** An upload that produced no answer: `civilization.client.upload.UploadError`. */
export { UploadError } from "../../../../../civilization/client/upload.js";

/**
 * Send the request, answer every content channel the civilization opens
 * from `source` — asked with the file's path as the request named
 * it, or `null` for a file upload — and hand back the civilization's one
 * answer, whichever it is: see `civilization.client.upload` for the
 * exchange.
 *
 * `signal` gives the request up before its answer: it is let go of,
 * which sends its cancel, and the civilization stops it where the cancel
 * arrives; the promise rejects with the signal's reason.
 */
export function execute(handle: Handle, frame: request.Frame, source: upload.Source, signal?: AbortSignal): Promise<response.Frame> {
  return upload.execute(handle, frame, request.encode, ask, response.decode, source, signal);
}

/** The content ask, read: which file. */
function ask(payload: Uint8Array): string | null {
  return channel_request.decode(payload).path ?? null;
}
