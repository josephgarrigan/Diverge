// Opening the scope, what the database says, and the way in.

import type { Handle } from "../../../../../../../wire/client/handle.js";
import { decodeServerFrame } from "../../../../../../../wire/frame/server.js";
import * as stream from "../../../../../../../civilization/client/stream.js";
import { open } from "../../../../../../../civilization/client/one_shot.js";
import * as channel_request from "../channel_request/index.js";
import * as request from "../request/index.js";
import * as response from "../../server/response/index.js";

/** Why the scope did not open: `civilization.client.OpenError`. */
export { OpenError } from "../../../../../../../civilization/client/error.js";

/** The civilization's answers, in order, until the finish. */
export type ExecuteStream = stream.ExecuteStream<response.Item>;

/**
 * The way into an open connection: each call one channel request on
 * the scope. The rejections are the handle's `SendError`.
 */
export class Connection {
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

  /**
   * Send `bytes` of the frontend protocol toward the database;
   * resolves once the civilization has taken them — the channel's finish.
   * The next is sent once this resolves, which keeps them in order.
   */
  async send(bytes: Uint8Array): Promise<void> {
    const channel = await this.#handle.sendChannelRequest(this.#scope, channel_request.encode({ bytes }));
    for (;;) {
      const frame = await channel.responseReceiver.next();
      if (frame === undefined || decodeServerFrame(frame).kind === "channel_response_finish") {
        return;
      }
    }
  }

  /**
   * End the session. Resolves once the request is written; the
   * scope's finish, which is the civilization's answer to it, arrives on the
   * stream.
   */
  async close(): Promise<void> {
    const channel = await this.#handle.sendChannelRequest(this.#scope, channel_request.encode("close"));
    // The close's own channel is answered by its bare finish, read by nobody.
    channel.responseReceiver.letGo();
  }
}

/**
 * Open the connection: the stream of what the database says, and the
 * `Connection` that writes to it and closes it. Leaving the stream
 * before its finish sends the scope's cancel, which ends the session
 * too.
 */
export async function execute(handle: Handle, frame: request.Frame): Promise<[ExecuteStream, Connection]> {
  const scope = await open(handle, frame, request.encode);
  return [new stream.ExecuteStream(scope, response.decode), new Connection(handle, scope.scope)];
}
