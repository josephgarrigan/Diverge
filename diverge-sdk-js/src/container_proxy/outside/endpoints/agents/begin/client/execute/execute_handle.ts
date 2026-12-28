// The begin scope, held for the connection's life.

import type { Handle } from "../../../../../../../wire/client/handle.js";
import { ChannelStream } from "../../../../../../../provider/endpoints/containers/client/channel_stream.js";
import { OpenError } from "../../../../../../../provider/endpoints/containers/client/error.js";
import { unary } from "../../../../../../../provider/endpoints/containers/client/unary.js";
import * as civilization_client from "../../../../../../../shared/containers/civilization/client/frame.js";
import type * as enqueue from "../../../../../../../shared/containers/enqueue/request/request.js";
import * as enqueue_response from "../../../../../../../shared/containers/enqueue/response/frame.js";
import * as channel_request from "../channel_request/frame.js";

/**
 * The begin scope an agent container's server holds.
 *
 * Every channel the server may open on it is a method here — a
 * message for the agent, the server's half of a database connection
 * and of a civilization connection — and so is answering a channel the
 * proxy opened, by the proxy's own channel number. Copies share the
 * scope.
 *
 * Letting go of it does nothing: no frame is sent. The scope is the
 * connection's life, and the connection ends when the container does.
 */
export class ExecuteHandle {
  readonly #handle: Handle;
  readonly #scope: number;

  constructor(handle: Handle, scope: number) {
    this.#handle = handle;
    this.#scope = scope;
  }

  /** The scope's number, as this end minted it. */
  get scope(): number {
    return this.#scope;
  }

  /**
   * A batch of messages for the agent, in order — starting a loop when
   * none runs, handed to the program's queue when one does — answered
   * with its fate, every message's alike, whenever that is known;
   * nothing times it out. The request is whole: its `index` among the
   * scope's enqueues, and its item — a batch of chat messages, or one
   * structured decision, which starts a run of its own or joins an open
   * one a decision started, and waits for any other run to end.
   */
  enqueue(request: enqueue.Request): Promise<enqueue_response.Frame> {
    return unary<enqueue_response.Frame, never>(this.#handle, this.#scope, channel_request.encode({ enqueue: request }), (payload) => ({
      item: enqueue_response.decode(payload),
    }));
  }

  /**
   * The server's half of a civilization connection the proxy announced,
   * quoting the id the proxy minted: what comes back is every client
   * frame the program sent on it, until the finish, which is the
   * program's socket ended. See `shared.containers.civilization`.
   */
  async civilization(connectionId: number): Promise<ChannelStream<civilization_client.Owned, never>> {
    const channel = await this.#open(channel_request.encode({ civilization: { connection_id: connectionId } }));
    return new ChannelStream<civilization_client.Owned, never>(channel.responseReceiver, (payload) => ({ item: civilization_client.decode(payload) }));
  }

  /**
   * The server's half of a database connection the proxy announced,
   * quoting the id the proxy minted: what comes back is everything the
   * container's driver wrote, until the finish.
   */
  async postgres(connectionId: number): Promise<ChannelStream<Uint8Array, never>> {
    const channel = await this.#open(channel_request.encode({ postgres: { connection_id: connectionId } }));
    return new ChannelStream<Uint8Array, never>(channel.responseReceiver, (payload) => ({ item: payload }));
  }

  /** One answer on a channel the proxy opened, by its number. */
  respond(channel: number, payload: Uint8Array): Promise<void> {
    return this.#handle.sendChannelResponse(this.#scope, channel, payload);
  }

  /** The end of the answers on a channel the proxy opened. */
  finish(channel: number): Promise<void> {
    return this.#handle.sendChannelResponseFinish(this.#scope, channel);
  }

  async #open(payload: Uint8Array) {
    try {
      return await this.#handle.sendChannelRequest(this.#scope, payload);
    } catch (cause) {
      throw new OpenError("send", cause);
    }
  }
}
