// One request the provider forwarded, and its two halves.

import type { Handle } from "../../../../../../wire/client/handle.js";
import type { Receiver } from "../../../../../../wire/client/receiver.js";
import { decodeServerFrame } from "../../../../../../wire/frame/server.js";
import * as input from "../../../../../../shared/containers/frontend/input.js";
import * as output from "../../../../../../shared/containers/frontend/output/index.js";
import type { Head } from "../../../../../../shared/containers/frontend/request/head.js";
import type { Error as Refusal } from "../../../../../../shared/error.js";
import type * as announced from "../../server/channel_request/index.js";
import * as channel_request from "../channel_request/index.js";

/**
 * One piece of a forwarded request's body: a piece of the request's
 * body, or, after a `101`, of what the caller sends; or `end`, the
 * body whole, nothing following it but the channel's finish.
 */
export type Piece = { readonly body: Uint8Array } | "end";

/**
 * The body of a forwarded request: the connector's half, read.
 * Letting go of it sends nothing: the half has no cancel of its own,
 * and the provider ends it at the request's end, which the `Answer`'s
 * finish is.
 */
export class Body implements AsyncIterable<Piece> {
  readonly #receiver: Receiver<Uint8Array>;
  #over = false;

  constructor(receiver: Receiver<Uint8Array>) {
    this.#receiver = receiver;
  }

  /** The next piece, or `undefined` at the half's finish. A finish no `end` precedes is the caller gone. */
  async next(): Promise<Piece | undefined> {
    if (this.#over) {
      return undefined;
    }
    for (;;) {
      const bytes = await this.#receiver.next();
      if (bytes === undefined) {
        break;
      }
      let frame;
      try {
        frame = decodeServerFrame(bytes);
      } catch {
        break;
      }
      if (frame.kind !== "channel_response") {
        break;
      }
      let piece: input.Input;
      try {
        piece = input.decode(frame.payload);
      } catch {
        // A piece missing is no body: it ends here, and no `end`
        // precedes that.
        break;
      }
      // A provider sends no cancel, and a frame that is none of the
      // three is not read as one of them.
      if (piece === "end") {
        return "end";
      }
      if (piece !== "cancel") {
        return { body: piece.body.slice() };
      }
    }
    this.#over = true;
    return undefined;
  }

  /** Reading to the half's finish. */
  async *[Symbol.asyncIterator](): AsyncIterator<Piece> {
    for (;;) {
      const piece = await this.next();
      if (piece === undefined) {
        return;
      }
      yield piece;
    }
  }
}

/**
 * The response to a forwarded request: the provider's half, answered.
 * One `head`, then any number of `body`; or one `error` alone; then
 * `finish`. A finish no head precedes declines the request.
 *
 * A JavaScript value has no drop: an answer let go of without its
 * finish leaves the request waiting until the scope ends, so every
 * path through a holder ends in `finish`.
 */
export class Answer {
  readonly #handle: Handle;
  readonly #scope: number;
  readonly #channel: number;
  #finished = false;

  constructor(handle: Handle, scope: number, channel: number) {
    this.#handle = handle;
    this.#scope = scope;
    this.#channel = channel;
  }

  /** The response's head: its status and its headers. First, and once. */
  head(head: output.Head): Promise<void> {
    return this.#send({ head });
  }

  /** A piece of the response's body, or, after a `101`, of what goes to the caller. */
  body(bytes: Uint8Array): Promise<void> {
    return this.#send({ body: bytes });
  }

  /** No response, and why; or, after a head, the body broken off. Last before the finish. */
  error(error: Refusal): Promise<void> {
    return this.#send({ error });
  }

  /**
   * Resolves once the answer is over before its own finish: the scope
   * finished or was cancelled, or the connection ended. What an answer
   * that follows a source of its own waits on beside that source. A
   * handle that cannot tell — one that is not a socket's — never
   * resolves it.
   */
  over(): Promise<void> {
    const handle = this.#handle as Handle & { answerOver?: (scope: number, channel: number) => Promise<void> };
    return handle.answerOver === undefined ? new Promise<void>(() => {}) : handle.answerOver(this.#scope, this.#channel);
  }

  /** Whether `finish` has been called. */
  get finished(): boolean {
    return this.#finished;
  }

  /** End the answer: the response is whole, or, with no head sent, the request is declined. Finishing twice is nothing. */
  async finish(): Promise<void> {
    if (this.#finished) {
      return;
    }
    this.#finished = true;
    await this.#handle.sendChannelResponseFinish(this.#scope, this.#channel);
  }

  async #send(frame: output.Frame): Promise<void> {
    await this.#handle.sendChannelResponse(this.#scope, this.#channel, output.encode(frame));
  }
}

/**
 * One HTTP request the provider forwarded on an exposure the
 * connector serves: its head, and what answers it. It is answered one
 * of three ways:
 *
 * 1. `take`: the connector's half is opened, quoting the id, and what
 *    comes back is the request's `Body` and the `Answer` to give the
 *    response on.
 * 2. `answer`: the `Answer` alone. The connector opens no half, and
 *    the request's body is read by nobody.
 * 3. `decline`: the provider's half is finished with no response.
 */
export class Incoming {
  /** The request's id: what the connector's half quotes. */
  readonly request_id: number;
  /** The request's head. Its path is what follows the exposure's path in the URL, query included. */
  readonly head: Head;
  readonly #handle: Handle;
  readonly #scope: number;
  readonly #answer: Answer;

  constructor(handle: Handle, scope: number, channel: number, frame: announced.Frame) {
    const { request_id, ...head } = frame;
    this.request_id = request_id;
    this.head = head;
    this.#handle = handle;
    this.#scope = scope;
    this.#answer = new Answer(handle, scope, channel);
  }

  /**
   * Take the request: open the connector's half, and hand back the
   * body and the answer. A half that cannot open — the scope over, or
   * the connection — is the handle's `SendError`, and the request is
   * declined.
   */
  async take(): Promise<[Body, Answer]> {
    let half;
    try {
      half = await this.#handle.sendChannelRequest(this.#scope, channel_request.encode({ request: this.request_id }));
    } catch (error) {
      try {
        await this.#answer.finish();
      } catch {
        // The connection is gone; there is nobody to decline to.
      }
      throw error;
    }
    return [new Body(half.responseReceiver), this.#answer];
  }

  /** The answer alone, with no half opened: the request's body is read by nobody. */
  answer(): Answer {
    return this.#answer;
  }

  /** Decline the request: the provider's half finished with no response. */
  async decline(): Promise<void> {
    try {
      await this.#answer.finish();
    } catch {
      return;
    }
  }
}
