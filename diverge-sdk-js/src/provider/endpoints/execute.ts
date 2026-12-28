// The shapes a provider exchange is performed over, beside the
// civilization's: a stream whose terminal answers end it as errors, and a
// scope's cancel by its endpoint's own payload.
//
// Not a barrel's: every endpoint's `execute` imports it by path and
// states its own names over it — its `ExecuteStream`, its
// `ExecuteStreamError` and its `Cancel` — as each Rust endpoint
// defines its own. A one-answer exchange is the civilization's own shape,
// `civilization/client/one_shot`, since its reading is the same.

import type { Decode } from "../../wire/decode.js";
import { decodeServerFrame } from "../../wire/frame/server.js";
import type { Handle, Scope } from "../../wire/client/index.js";
import { SendError } from "../../wire/client/error.js";
import { OpenError } from "../../civilization/client/error.js";
import type { Error as Refusal } from "../../shared/error.js";

export { OpenError } from "../../civilization/client/error.js";

/** The kinds every stream fails by, before what its endpoint adds. */
export type StreamErrorKind = "closed" | "frame" | "misrouted" | "response";

/**
 * A stream that ended other than by its finish: the connection
 * ending; a frame that could not be read; a frame routed here by
 * mistake; a response that is not what the endpoint reads; or one of
 * the endpoint's own terminal answers, `K` — `unsupported`,
 * `already_open`, a `refused` carrying the provider's error as
 * `refusal`. Every one is terminal: nothing is read after it.
 */
export class ExecuteStreamError<K extends string = never> extends Error {
  /** Which. */
  readonly kind: StreamErrorKind | K;
  /** The provider's error, where the answer that ended the stream carried one. */
  readonly refusal: Refusal | undefined;

  constructor(kind: StreamErrorKind | K, cause?: unknown, refusal?: Refusal) {
    super(`the stream failed: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ExecuteStreamError";
    this.kind = kind;
    this.refusal = refusal;
  }
}

/**
 * Which answers end a stream as an error: for a frame, the kind it
 * fails by, and the provider's error where it carries one; nothing
 * for an answer that is an item.
 */
export type Terminal<T, K extends string> = (frame: T) => { readonly kind: K; readonly refusal?: Refusal } | undefined;

/**
 * The responses on a scope, each decoded, until the finish — which
 * ends the iteration and is never an item. An answer `terminal` names
 * ends the stream as its `ExecuteStreamError`, as does the connection
 * ending, a frame that will not read, or one that does not belong.
 * Leaving the loop before the finish, or `close`, lets go of the
 * stream, which sends its request's cancel where it has one (see
 * `wire/cancel.ts`).
 */
export class ExecuteStream<T, K extends string = never> implements AsyncIterable<T> {
  #scope: Scope | undefined;
  readonly #number: number;
  readonly #decode: Decode<T>;
  readonly #terminal: Terminal<T, K>;

  /** Over `scope`'s responses; `asked`, the caller reads the scope's channel requests itself. */
  constructor(scope: Scope, decode: Decode<T>, terminal: Terminal<T, K> = () => undefined, asked = false) {
    this.#scope = scope;
    this.#number = scope.scope;
    this.#decode = decode;
    this.#terminal = terminal;
    if (!asked) {
      scope.requestReceiver.letGo();
    }
  }

  /** The scope's number. */
  get scope(): number {
    return this.#number;
  }

  /** Whether the stream has ended, by its finish or an error. */
  get terminated(): boolean {
    return this.#scope === undefined;
  }

  /** Read nothing more: let go of the stream, sending its cancel where it has not finished. */
  close(): void {
    this.#scope?.responseReceiver.letGo();
    this.#scope = undefined;
  }

  #end(error: ExecuteStreamError<K>): ExecuteStreamError<K> {
    this.close();
    return error;
  }

  /** The next item, or `undefined` at the finish. */
  async next(): Promise<T | undefined> {
    const scope = this.#scope;
    if (scope === undefined) {
      return undefined;
    }
    const bytes = await scope.responseReceiver.next();
    if (bytes === undefined) {
      throw this.#end(new ExecuteStreamError<K>("closed"));
    }
    let frame;
    try {
      frame = decodeServerFrame(bytes);
    } catch (cause) {
      throw this.#end(new ExecuteStreamError<K>("frame", cause));
    }
    switch (frame.kind) {
      case "response":
        break;
      case "response_finish":
        this.#scope = undefined;
        return undefined;
      default:
        throw this.#end(new ExecuteStreamError<K>("misrouted"));
    }
    let item: T;
    try {
      item = this.#decode(frame.payload);
    } catch (cause) {
      throw this.#end(new ExecuteStreamError<K>("response", cause));
    }
    const terminal = this.#terminal(item);
    if (terminal !== undefined) {
      throw this.#end(new ExecuteStreamError<K>(terminal.kind, undefined, terminal.refusal));
    }
    return item;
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

/**
 * A scope's cancel: one channel request, the endpoint's own payload,
 * on the scope. It needs no room and never waits; the provider acts
 * on it where it arrives, answers its channel with a bare finish,
 * sends nothing more on the scope but its finish, and what was sent
 * before stands. A scope already finished is nothing to cancel: the
 * cancel is sent and its failure ignored, as the Rust's is.
 */
export class Cancel {
  readonly #handle: Handle;
  readonly #scope: number;
  readonly #payload: Uint8Array;

  constructor(handle: Handle, scope: number, payload: Uint8Array) {
    this.#handle = handle;
    this.#scope = scope;
    this.#payload = payload;
  }

  /** The scope's number. */
  get scope(): number {
    return this.#scope;
  }

  /** Ask the provider to finish the scope. */
  async cancel(): Promise<void> {
    try {
      const channel = await this.#handle.sendChannelRequest(this.#scope, this.#payload);
      channel.responseReceiver.letGo();
    } catch (error) {
      if (error instanceof SendError) {
        return;
      }
      throw error;
    }
  }
}

/** Open a scope with `payload`: the `send` `OpenError` where the frame will not go. */
export async function open(handle: Handle, payload: Uint8Array): Promise<Scope> {
  try {
    return await handle.sendRequest(payload);
  } catch (cause) {
    throw new OpenError("send", cause);
  }
}
