// A queue, read from one end, that says when it is read.

/**
 * What a reader tells the end that feeds it (see the credit rules in
 * `window.ts`): `took`, each item its consumer takes off the queue;
 * and `finishes`, whether an item is its stream's last.
 */
export interface Hooks<T> {
  readonly took?: (item: T) => void;
  readonly finishes?: (item: T) => boolean;
}

/**
 * The receiving end of a queue: what a scope's responses arrive on,
 * and a channel's. `push` never blocks; `next` resolves with the next
 * item, or with `undefined` once the queue is closed and drained.
 *
 * The rules:
 *
 * 1. Every item a consumer takes — from the queue, or handed straight
 *    to a reader already waiting — is told to `took`. That is what
 *    gives the far end room for one more, so what the queue holds is
 *    at most `AHEAD` items ahead of its reader (`depth`).
 * 2. The stream is over for the reader once it takes the finish, or
 *    the end.
 * 3. `letGo` reads nothing more: the queue is emptied and closed, and
 *    where the stream is not over the cancel the reader was armed with
 *    (`arm`) is sent — once. A reader armed with none sends nothing:
 *    its stream stays open, and its sender holds no room.
 * 4. Iterating it is reading it to the end; leaving the loop early
 *    (`break`, `return`, a throw) lets go of it.
 * 5. `disarm` is for a reader that has what it came for, on a stream
 *    with nothing left but its finish: it sends no cancel from then
 *    on, and what still arrives is taken and discarded, rule 1 kept.
 * 6. Closing it twice, or pushing after a close, is nothing.
 */
export class Receiver<T> implements AsyncIterable<T> {
  readonly #items: T[] = [];
  readonly #waiting: Array<(item: T | undefined) => void> = [];
  readonly #hooks: Hooks<T>;
  #closed = false;
  #done = false;
  #discarding = false;
  #cancel: (() => void) | undefined;

  constructor(hooks: Hooks<T> = {}) {
    this.#hooks = hooks;
  }

  /** Rule 1, and rule 2 for a finish. */
  #took(item: T): void {
    if (this.#hooks.finishes?.(item) === true) {
      this.#done = true;
    }
    this.#hooks.took?.(item);
  }

  /** One more item, handed straight to a waiting reader if any. */
  push(item: T): void {
    if (this.#closed) {
      return;
    }
    if (this.#discarding) {
      this.#took(item);
      return;
    }
    const waiter = this.#waiting.shift();
    if (waiter === undefined) {
      this.#items.push(item);
    } else {
      this.#took(item);
      waiter(item);
    }
  }

  /** The end: every reader waiting is woken with `undefined`. */
  close(): void {
    if (this.#closed) {
      return;
    }
    this.#closed = true;
    for (const waiter of this.#waiting.splice(0)) {
      waiter(undefined);
    }
  }

  /** Give the reader the cancel rule 3 sends: the one its stream's own protocol defines for it. */
  arm(cancel: () => void): void {
    this.#cancel = cancel;
  }

  /** Rule 3. */
  letGo(): void {
    if (this.#discarding) {
      return;
    }
    this.#items.length = 0;
    this.close();
    if (this.#done) {
      return;
    }
    this.#done = true;
    const cancel = this.#cancel;
    this.#cancel = undefined;
    cancel?.();
  }

  /** Rule 5. */
  disarm(): void {
    this.#cancel = undefined;
    if (this.#done || this.#discarding || this.#closed) {
      return;
    }
    this.#discarding = true;
    for (const item of this.#items.splice(0)) {
      this.#took(item);
    }
    for (const waiter of this.#waiting.splice(0)) {
      waiter(undefined);
    }
  }

  get closed(): boolean {
    return this.#closed;
  }

  /** How many items wait to be taken. */
  get depth(): number {
    return this.#items.length;
  }

  /** The next item, or `undefined` at the end. Rules 1 and 2. */
  next(): Promise<T | undefined> {
    if (this.#items.length > 0) {
      const item = this.#items.shift() as T;
      this.#took(item);
      return Promise.resolve(item);
    }
    if (this.#discarding) {
      return Promise.resolve(undefined);
    }
    if (this.#closed) {
      this.#done = true;
      return Promise.resolve(undefined);
    }
    return new Promise((resolve) => this.#waiting.push(resolve));
  }

  /** Rule 4. */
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
      this.letGo();
    }
  }
}
