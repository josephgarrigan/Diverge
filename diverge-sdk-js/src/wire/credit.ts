// `AHEAD` frames ahead: how a reader keeps its sender from outrunning it.
//
// Every stream on a connection — a scope's responses, a scope's
// channel requests, a channel's responses, in either direction — is
// paced by its reader. The rules:
//
// 1. Every stream opens with room for exactly `AHEAD` frames.
// 2. A sender sends a response, a channel request or a channel
//    response only while it has room, and sending spends it. Without
//    room the send waits (`Window.take`); only that stream waits, and
//    the connection carries every other one meanwhile.
// 3. A finish needs no room and never waits: a reader's queue holds at
//    most `AHEAD` frames and the finish behind them (`DEPTH`).
// 4. The reader gives room back (`RESPONSES`, `REQUESTS`) when its
//    consumer TAKES a frame off the queue, not when the frame is
//    filed, one credit for each frame taken. One frame is being worked
//    on while up to `AHEAD` more wait; that is the whole of "ahead". A
//    credit says that and nothing else.
// 5. A reader that reads no more sends nothing for it: its stream
//    stays open, and its sender holds no room. What stops a sender is
//    a cancel — see `cancel.ts` — which is a frame of the thing it
//    stops, and which a reader that is let go of sends of its own
//    accord where its stream has one (`Receiver.arm`).
// 6. A cancel needs no room and never waits, as a finish does not: it
//    is not filed in a reader's queue, and is acted on where it
//    arrives.
// 7. A frame that arrives on a stream whose queue is full broke rule 2,
//    and ends the connection. A credit for a stream the sender does not
//    know — one that already ended — is nothing.
// 8. A scope that finishes or is cancelled, a channel that is
//    cancelled, or a connection that ends, ends every window under it,
//    and a send waiting on one returns (`Ended`).
// 9. Opening a scope is not paced: a server reads requests as its
//    session yields them.
// 10. A sender may wait for all its room to come back without spending
//     any (`Window.ready`): all of it back, `AHEAD` again, is every frame
//     it sent on the stream taken by the reader's consumer (rule 4) —
//     the receipt.
//
// Which bounds memory, everywhere: what can sit in a queue is `AHEAD`
// frames and one finish per stream, beside the one its consumer is
// working on.

import { CHANNEL_RESPONSE_FINISH, RESPONSE_FINISH } from "./frame/kind.js";
import { Receiver } from "./client/receiver.js";

export { Receiver };

/** How many frames a sender may have unread on one stream: the room every stream opens with (rule 1). */
export const AHEAD = 64;

/** How many frames a reader's queue holds: `AHEAD` frames, and the finish (rule 3). */
export const DEPTH = AHEAD + 1;

/** Room for one more frame on the response stream the header names: channel `0` for the scope's own responses, `N` for channel `N`'s. */
export const RESPONSES = 0;
/** Room for one more channel request in the scope. */
export const REQUESTS = 1;

/** What a credit says, as the one byte of its payload: room for one more frame, on one of the two kinds of stream. */
export type Kind = typeof RESPONSES | typeof REQUESTS;

/** The two kinds, and the kind a byte names. */
export const Kind = {
  RESPONSES,
  REQUESTS,
  /** The kind `byte` names; `undefined` for one this revision does not. */
  of(byte: number | undefined): Kind | undefined {
    return byte === RESPONSES || byte === REQUESTS ? byte : undefined;
  },
} as const;

/** One credit to send: the stream it is for, and what it says. */
export interface Credit {
  /** The scope. */
  readonly scope: number;
  /** The channel, in the numbering of the end sending the stream; `0` for the scope's own responses and for its channel requests. */
  readonly channel: number;
  /** What it says. */
  readonly kind: Kind;
}

/**
 * A cancel a reader sends when it is let go of before its stream's
 * finish (rule 5): the cancel of the scope it reads the answer of, or
 * of the one channel it reads the answer on. The epochs are what make
 * a late one nothing: a scope's or a channel's number may be minted
 * again once it has ended, and a cancel is sent only while the scope,
 * and the channel, are still the ones it was made for.
 */
export interface Cancel {
  /** The scope the cancel is sent in. */
  readonly scope: number;
  /** Which opening of that scope's number it was made for. */
  readonly epoch: number;
  /** The channel it cancels, and which opening of that number it was made for; `null` for the scope's own cancel. */
  readonly channel: readonly [channel: number, epoch: number] | null;
  /** The channel request's payload that is the cancel. */
  readonly payload: Uint8Array;
}

/** What a reader posts to its connection: a credit it owes (rule 4), or the cancel it sends on being let go of (rule 5). */
export type Post = { readonly kind: "credit"; readonly credit: Credit } | { readonly kind: "cancel"; readonly cancel: Cancel };

/** Where a reader posts: the connection's outbox, which sends what it is given beside whatever reads. */
export type Outbox = (post: Post) => void;

/**
 * Why a send will not happen (rule 8): the scope finished — or, of one
 * channel's window, its answer did; the connection ended; or the
 * stream's reader cancelled it, the scope or the one channel.
 */
export type Ended = "scope" | "connection" | "cancelled";

/**
 * One outgoing stream's room, shared by whoever sends on it and
 * whoever routes its credits.
 */
export class Window {
  #room = AHEAD;
  #ended: Ended | undefined;
  readonly #waiting: Array<() => void> = [];

  /**
   * Wait for room, and spend it (rule 2): `undefined` once spent; or
   * why there is no stream (rule 8), which outranks room.
   */
  async take(): Promise<Ended | undefined> {
    for (;;) {
      if (this.#ended !== undefined) {
        return this.#ended;
      }
      if (this.#room > 0) {
        this.#room -= 1;
        return undefined;
      }
      await this.#changed();
    }
  }

  /**
   * Wait for all the room to come back without spending any (rule 10):
   * `true` once the stream has `AHEAD` again — every frame sent on it
   * taken — and `false` once the stream ended (rule 8), which outranks
   * room as it does in `take`.
   */
  async ready(): Promise<boolean> {
    for (;;) {
      if (this.#ended !== undefined) {
        return false;
      }
      if (this.#room >= AHEAD) {
        return true;
      }
      await this.#changed();
    }
  }

  /** Why the stream ended, once it has (rule 8); `undefined` while it is open. */
  ended(): Ended | undefined {
    return this.#ended;
  }

  /** Resolves once the stream has ended (rule 8), with why: what a sender whose work has a cost of its own waits on beside that work to stop it. */
  async over(): Promise<Ended> {
    for (;;) {
      if (this.#ended !== undefined) {
        return this.#ended;
      }
      await this.#changed();
    }
  }

  /** A credit arrived: room for one more. */
  apply(_kind: Kind = RESPONSES): void {
    this.#room += 1;
    this.#wake();
  }

  /** A credit arrived: room for one more. The same as `apply`. */
  credit(): void {
    this.apply();
  }

  /**
   * Rule 8. The first ending stands, and `true` is this call having
   * been it: what lets two ends of one stream — a handler finishing
   * it, a cancel arriving for it — settle between them which sends its
   * finish, so that exactly one does.
   */
  end(why: Ended): boolean {
    if (this.#ended !== undefined) {
      return false;
    }
    this.#ended = why;
    this.#wake();
    return true;
  }

  #changed(): Promise<void> {
    return new Promise<void>((resolve) => this.#waiting.push(resolve));
  }

  #wake(): void {
    for (const resolve of this.#waiting.splice(0)) {
      resolve();
    }
  }
}

/** Whether a whole frame is a finish: type `3` or `6`, the only two that end a stream, in either direction. */
export function finishes(frame: Uint8Array): boolean {
  return frame[0] === RESPONSE_FINISH || frame[0] === CHANNEL_RESPONSE_FINISH;
}

/** The router's end of a reader's queue: in one thread, the reader itself, which `file` pushes into. */
export type Filer = Receiver<Uint8Array>;

/**
 * A reader of one stream: whole frames, header included, in the order
 * they arrived, with its credits posted to `outbox` as rule 4 says —
 * for the stream `(scope, channel)`, its channel requests if
 * `requests`. Armed with no cancel; `arm` gives it the one rule 5
 * sends, and `armWith` one as a `Cancel` posted to the same outbox.
 */
export function receiver(outbox: Outbox, scope: number, channel: number, requests: boolean): Receiver<Uint8Array> {
  const kind: Kind = requests ? REQUESTS : RESPONSES;
  return new Receiver<Uint8Array>({
    took: (frame) => {
      if (!finishes(frame)) {
        outbox({ kind: "credit", credit: { scope, channel, kind } });
      }
    },
    finishes,
  });
}

/** Arm `reader` with `cancel`, posted to `outbox` when it is let go of before its stream's finish (rule 5). */
export function armWith(reader: Receiver<Uint8Array>, outbox: Outbox, cancel: Cancel): void {
  reader.arm(() => outbox({ kind: "cancel", cancel }));
}

/** A frame arrived with no room for it (rule 7). */
export class Overrun extends Error {
  constructor() {
    super("a frame arrived on a stream with no room for it");
    this.name = "Overrun";
  }
}

/**
 * File a frame into a reader's queue (rule 7): an `Overrun` if the
 * queue was full, which ends the connection; a reader that is gone
 * takes nothing, which is fine, and so does no reader at all.
 */
export function file(filer: Filer | undefined, frame: Uint8Array): Overrun | undefined {
  if (filer === undefined || filer.closed) {
    return undefined;
  }
  if (filer.depth >= DEPTH) {
    return new Overrun();
  }
  filer.push(frame);
  return undefined;
}
