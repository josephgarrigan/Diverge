// Asking how much the caller may still use.

import type { Handle } from "../../../../wire/client/handle.js";
import * as one_shot from "../../../../civilization/client/one_shot.js";
import * as request from "./request/index.js";
import * as response from "../server/response/index.js";

/**
 * Ask a provider how much the caller may still use: the one answer, JSON, decoded into
 * the response frame. It reads one frame and leaves; the finish that
 * follows is never read. There is no timeout: a provider that never
 * answers is waited on until the connection dies. It has no refusal —
 * a provider answers every such request — so every failure is the
 * machinery underneath, a `OneShotError`: the request not sent, the
 * connection ending, a frame that will not read, the scope finished
 * without an answer, or an answer that will not parse.
 */
export function execute(handle: Handle): Promise<response.Frame> {
  return one_shot.execute(handle, {}, request.encode, response.decode);
}
