// Performing the exchange: the answer, and the way in.

import { CHUNK_SIZE } from "../../../../../limits.js";
import { SendError } from "../../../../../wire/client/error.js";
import type { Handle } from "../../../../../wire/client/handle.js";
import * as stream from "../../../../../civilization/client/stream.js";
import { open } from "../../../../../civilization/client/one_shot.js";
import * as request from "./request/index.js";
import * as channel_request from "./channel_request/index.js";
import * as response from "../server/response/index.js";

/** The stream: one item per response, ended by the civilization's finish. */
export type ExecuteStream = stream.ExecuteStream<response.Item>;

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../civilization/client/error.js";

/**
 * Send the request and hand back its answer — each item a
 * `response.Item`, a body with its bytes — and the `Frontend` that
 * writes its body and cancels it. Leaving the stream early lets go of it,
 * which sends its cancel: the civilization drops the request.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<[stream.ExecuteStream<response.Item>, Frontend]> {
  const scope = await open(handle, frame, request.encode);
  return [new stream.ExecuteStream(scope, response.decode), new Frontend(handle, scope.scope)];
}

/**
 * The way into an open frontend request: each call one channel request
 * on the scope. A scope already finished takes nothing more, and is not
 * an error.
 */
export class Frontend {
  readonly #handle: Handle;
  readonly #scope: number;

  constructor(handle: Handle, scope: number) {
    this.#handle = handle;
    this.#scope = scope;
  }

  /** The scope's number, for a caller that keeps its own books. */
  get scope(): number {
    return this.#scope;
  }

  /** Send a piece of the body; resolves once the civilization has taken it. Send the next once this resolves. */
  async body(bytes: Uint8Array): Promise<void> {
    // Pieces of the size of one, in order.
    for (let at = 0; at < bytes.length; at += CHUNK_SIZE) {
      await this.#send({ body: bytes.subarray(at, at + CHUNK_SIZE) }, true);
    }
  }

  /** End the body; resolves once the civilization has taken it. */
  end(): Promise<void> {
    return this.#send("end", true);
  }

  /** Drop the request where the cancel arrives; the scope's finish follows on the answer, and nothing else. */
  cancel(): Promise<void> {
    return this.#send("cancel", false);
  }

  async #send(frame: channel_request.Frame, wait: boolean): Promise<void> {
    try {
      const channel = await this.#handle.sendChannelRequest(this.#scope, channel_request.encode(frame));
      // The channel's one frame is its finish.
      if (wait) {
        await channel.responseReceiver.next();
      }
      channel.responseReceiver.letGo();
    } catch (error) {
      if (error instanceof SendError && error.kind === "scope") {
        return;
      }
      throw error;
    }
  }
}
