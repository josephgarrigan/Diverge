// A scope's main stream after its opening, read to the finish.
//
// Internal: the one reader behind every stream an executor here hands
// back — a begin's conversation or activity, a tree, a read, an exec's
// output — each of which says what an item is, what a refusal is, and
// names its own error.

import { decodeServerFrame } from "../../../wire/frame/server.js";
import type { Receiver } from "../../../wire/client/receiver.js";

/** Why a main stream stopped short of its finish. */
export type StreamFailure = "closed" | "frame" | "misrouted" | "response" | "refused" | "too_large";

/**
 * How one response is read: the item it is, the proxy's refusal that
 * ends the stream, its word that what comes next is over
 * `MAX_VALUE_SIZE`, which ends it too, or a response that cannot be on
 * this stream at all.
 * A throw is a response that would not decode.
 */
export type Read<T, R> = (payload: Uint8Array) => { readonly item: T } | { readonly refusal: R } | "misrouted" | "too_large";

/** The error a stream ends with, made by the stream's own class. */
export type Fail<R, E> = (kind: StreamFailure, cause?: unknown, refusal?: R) => E;

/**
 * The responses on a scope after its opening, each read by `read`,
 * until the proxy's finish — which ends the iteration and is never an
 * item. The rules, the Rust's `Stream` as an async iterable:
 *
 * 1. Zero or more items, then the end, or exactly one error and the
 *    end. Every error is terminal: `next` after it is `undefined`.
 * 2. The connection ending with the scope open is `closed`; a frame
 *    that would not decode, `frame`; a frame that is not a response,
 *    `misrouted`; a response this stream cannot read, `response`; the
 *    proxy's refusal, `refused`, carrying it; its word that what
 *    comes next is over the limit, `too_large`.
 * 3. There is no timeout: a quiet scope is a scope still running.
 * 4. Leaving a loop early, or `close`, lets go of the scope's answer,
 *    which sends the request's cancel where it has one.
 */
export class MainStream<T, R, E> implements AsyncIterable<T> {
  #receiver: Receiver<Uint8Array> | undefined;
  readonly #read: Read<T, R>;
  readonly #fail: Fail<R, E>;

  constructor(receiver: Receiver<Uint8Array>, read: Read<T, R>, fail: Fail<R, E>) {
    this.#receiver = receiver;
    this.#read = read;
    this.#fail = fail;
  }

  /** Whether the stream has ended, by its finish or an error. */
  get terminated(): boolean {
    return this.#receiver === undefined;
  }

  /** The next item, or `undefined` at the finish. Rules 1 and 2. */
  async next(): Promise<T | undefined> {
    const receiver = this.#receiver;
    if (receiver === undefined) {
      return undefined;
    }
    const bytes = await receiver.next();
    if (bytes === undefined) {
      throw this.#end("closed");
    }
    let frame;
    try {
      frame = decodeServerFrame(bytes);
    } catch (cause) {
      throw this.#end("frame", cause);
    }
    switch (frame.kind) {
      case "response":
        break;
      case "response_finish":
        this.#receiver = undefined;
        return undefined;
      default:
        throw this.#end("misrouted");
    }
    let read;
    try {
      read = this.#read(frame.payload);
    } catch (cause) {
      throw this.#end("response", cause);
    }
    if (read === "misrouted" || read === "too_large") {
      throw this.#end(read);
    }
    if ("refusal" in read) {
      throw this.#end("refused", undefined, read.refusal);
    }
    return read.item;
  }

  #end(kind: StreamFailure, cause?: unknown, refusal?: R): E {
    this.close();
    return this.#fail(kind, cause, refusal);
  }

  /** Rule 4: read nothing more. Closing it twice, or after its end, is nothing. */
  close(): void {
    this.#receiver?.letGo();
    this.#receiver = undefined;
  }

  /** Reading to the end; leaving the loop early closes it. */
  async *[Symbol.asyncIterator](): AsyncIterator<T> {
    try {
      for (;;) {
        const item = await this.next();
        if (item === undefined) {
          return;
        }
        yield item;
      }
    } finally {
      this.close();
    }
  }
}
