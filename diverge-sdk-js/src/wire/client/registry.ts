// Where frames should go: the registrations the router reads.

import type { Cancels } from "../cancel.js";
import { Window, finishes, receiver, type Ended, type Kind } from "../credit.js";
import type { Receiver } from "./receiver.js";
import { Meter } from "./traffic.js";

export { finishes };

/**
 * One open scope: its two receivers, the channels this end opened in
 * it, this end's room on what it sends there (see `../credit.ts`), what
 * its request says of cancels (see `../cancel.ts`), and whether this
 * end has sent the scope's cancel.
 */
export interface Entry {
  /** The scope's own answer. */
  readonly responseReceiver: Receiver<Uint8Array>;
  /** The server's channel requests inside it. */
  readonly requestReceiver: Receiver<Uint8Array>;
  /** The channels this end opened, by this end's number. */
  readonly channels: Map<number, Receiver<Uint8Array>>;
  /** This end's room for channel requests in the scope. */
  readonly asked: Window;
  /** This end's room on each channel the server opened, by the server's number. */
  readonly answers: Map<number, Window>;
  /** What the scope's request says of cancels. */
  readonly cancels: Cancels;
  /** This end sent the scope's cancel: nothing more is sent in it. */
  cancelled: boolean;
}

/** How a credit is sent: the stream it names, and what it says. */
export type Post = (scope: number, channel: number, kind: Kind) => void;

/**
 * Every scope open on one connection, by number, each with every
 * channel this end opened inside it. The handle registers before it
 * writes, and the router removes on a finish — a scope's finish
 * removing the scope and every channel inside it, and ending its
 * windows — which is also what makes a number free to mint again.
 * Shared between the two halves directly: in one thread, a map is the
 * channel the Rust sends its `Registration`s and closures over. What
 * else the two halves share is here with it: the connection's
 * counters, and the word that it is being closed.
 */
export class Registry {
  readonly #scopes = new Map<number, Entry>();
  readonly #post: Post;
  /** The connection's counters: see `Meter`. */
  readonly meter = new Meter();
  /**
   * `true` once the connection is being closed (see
   * `SocketHandle.close`): what the router and every send stop at.
   */
  closing = false;

  constructor(post: Post) {
    this.#post = post;
  }

  #receiver(scope: number, channel: number, requests: boolean): Receiver<Uint8Array> {
    return receiver(
      (posted) => {
        if (posted.kind === "credit") {
          this.#post(posted.credit.scope, posted.credit.channel, posted.credit.kind);
        }
      },
      scope,
      channel,
      requests,
    );
  }

  /** Whether `scope` is open. */
  has(scope: number): boolean {
    return this.#scopes.has(scope);
  }

  /** The entry for `scope`, if open. */
  get(scope: number): Entry | undefined {
    return this.#scopes.get(scope);
  }

  /** Register a scope, its receivers and its room fresh, and what its request says of cancels. */
  open(scope: number, cancels: Cancels): Entry {
    const entry: Entry = {
      responseReceiver: this.#receiver(scope, 0, false),
      requestReceiver: this.#receiver(scope, 0, true),
      channels: new Map(),
      asked: new Window(),
      answers: new Map(),
      cancels,
      cancelled: false,
    };
    this.#scopes.set(scope, entry);
    return entry;
  }

  /** Register a channel in an open scope; `undefined` if the scope is not. */
  openChannel(scope: number, channel: number): Receiver<Uint8Array> | undefined {
    const entry = this.#scopes.get(scope);
    if (entry === undefined) {
      return undefined;
    }
    const opened = this.#receiver(scope, channel, false);
    entry.channels.set(channel, opened);
    return opened;
  }

  /**
   * This end sent the scope's cancel: it is marked so, and every
   * window under it ends, so a send that waits fails `scope` and a
   * later one is refused. The scope stays registered until its
   * finish, which the server sends where the cancel arrives.
   */
  cancelScope(entry: Entry): void {
    entry.cancelled = true;
    entry.asked.end("cancelled");
    for (const window of entry.answers.values()) {
      window.end("cancelled");
    }
  }

  /** Remove a scope: close its receivers and its channels', and end its windows. */
  closeScope(scope: number, why: Ended = "scope"): void {
    const entry = this.#scopes.get(scope);
    if (entry === undefined) {
      return;
    }
    this.#scopes.delete(scope);
    entry.responseReceiver.close();
    entry.requestReceiver.close();
    for (const opened of entry.channels.values()) {
      opened.close();
    }
    entry.asked.end(why);
    for (const window of entry.answers.values()) {
      window.end(why);
    }
  }

  /** Remove one channel and close its receiver; the scope stays. */
  closeChannel(scope: number, channel: number): void {
    const entry = this.#scopes.get(scope);
    const opened = entry?.channels.get(channel);
    if (entry === undefined || opened === undefined) {
      return;
    }
    entry.channels.delete(channel);
    opened.close();
  }

  /** Remove every scope: the connection is gone. */
  closeAll(): void {
    for (const scope of [...this.#scopes.keys()]) {
      this.closeScope(scope, "connection");
    }
  }
}

