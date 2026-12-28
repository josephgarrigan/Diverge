// One request, a stream of answers.

import type { Decode, Encode } from "../../wire/index.js";
import { decodeServerFrame } from "../../wire/frame/server.js";
import type { Handle, Scope } from "../../wire/client/index.js";
import { Cancel } from "./cancel.js";
import { StreamError } from "./error.js";

export { OpenError, StreamError } from "./error.js";

/**
 * How a stream's item is read out of one response: the payload after
 * the envelope, to the item.
 */
export type Decoder<T> = Decode<T>;
import { open } from "./one_shot.js";

/**
 * The responses on a scope, each decoded, until the finish — which
 * ends the iteration and is never an item. The connection ending
 * first is the `closed` error; a quiet scope is a scope still
 * running. Leaving the loop before the finish — `break`, `return`, a
 * throw — or `close`, lets go of the stream, which sends its
 * request's cancel where it has one (see `wire/cancel.ts`): the
 * civilization stops the work where the cancel arrives.
 */
export class ExecuteStream<T> implements AsyncIterable<T> {
  readonly #scope: Scope;
  readonly #decode: Decode<T>;

  /**
   * Over `scope`'s responses. `asked` is `true` for the one kind of
   * stream whose caller also reads what the server asks on the scope,
   * and answers it; absent, nobody does.
   */
  constructor(scope: Scope, decode: Decode<T>, asked = false) {
    this.#scope = scope;
    this.#decode = decode;
    // A stream reads its answers alone: the server's channel requests
    // are read by nobody, unless the caller reads them itself.
    if (!asked) {
      scope.requestReceiver.letGo();
    }
  }

  /**
   * Read nothing more: the stream is let go of, and where it has not
   * finished its request's cancel is sent. Closing it twice, or after
   * its finish, is nothing.
   */
  close(): void {
    this.#scope.responseReceiver.letGo();
  }

  /** The scope's number, for a cancel. */
  get scope(): number {
    return this.#scope.scope;
  }

  /** The next item, or `undefined` at the finish. */
  async next(): Promise<T | undefined> {
    const bytes = await this.#scope.responseReceiver.next();
    if (bytes === undefined) {
      throw new StreamError("closed");
    }
    let frame;
    try {
      frame = decodeServerFrame(bytes);
    } catch (cause) {
      throw new StreamError("frame", cause);
    }
    switch (frame.kind) {
      case "response":
        try {
          return this.#decode(frame.payload);
        } catch (cause) {
          throw new StreamError("response", cause);
        }
      case "response_finish":
        return undefined;
      default:
        throw new StreamError("misrouted");
    }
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

/** Send `request` and hand back its stream of answers. */
export async function execute<Q, T>(handle: Handle, request: Q, encode: Encode<Q>, decode: Decode<T>): Promise<ExecuteStream<T>> {
  const scope = await open(handle, request, encode);
  return new ExecuteStream(scope, decode);
}

/**
 * Send `request` and hand back its stream of answers and the cancel
 * that ends it: one channel request on the scope, which the civilization
 * acts on where it arrives, finishing the scope, and what was sent
 * before it arrived stands.
 */
export async function executeCancellable<Q, T>(
  handle: Handle,
  request: Q,
  encode: Encode<Q>,
  decode: Decode<T>,
): Promise<[ExecuteStream<T>, Cancel]> {
  const scope = await open(handle, request, encode);
  return [new ExecuteStream(scope, decode), new Cancel(handle, scope.scope)];
}
