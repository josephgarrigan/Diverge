// A scope's cancel.

import { SendError } from "../../wire/client/error.js";
import type { Handle } from "../../wire/client/handle.js";

/**
 * The one byte every cancellable scope's cancel is: the tag of the
 * scope's one channel request, which carries nothing.
 */
const CANCEL = Uint8Array.of(0);

/**
 * A scope's cancel, held beside its stream or its pending answer: a
 * logs watch, a list kept open, a message not yet taken. One channel
 * request, the one byte `0`, on the scope. It needs no room and never
 * waits; the civilization acts on it where it arrives, answers its channel
 * with a bare finish, sends nothing more on the scope, and finishes
 * it, and what was sent before the cancel arrived stands. A scope
 * already finished is nothing to cancel, and is not an error; a scope
 * already cancelled, by this or by a reader let go of, is not
 * cancelled twice.
 *
 * Letting go of the stream before its finish sends the same cancel of
 * its own accord (see `wire/cancel.ts`): this is for a caller that
 * wants the scope ended while it goes on reading what was sent before.
 */
export class Cancel {
  readonly #handle: Handle;
  readonly #scope: number;

  constructor(handle: Handle, scope: number) {
    this.#handle = handle;
    this.#scope = scope;
  }

  /** The scope's number: what a channel this side opens on it names. */
  get scope(): number {
    return this.#scope;
  }

  /** Ask the civilization to finish the scope. */
  async cancel(): Promise<void> {
    try {
      // The cancel's own channel is answered by its bare finish, read
      // by nobody.
      const channel = await this.#handle.sendChannelRequest(this.#scope, CANCEL);
      channel.responseReceiver.letGo();
    } catch (error) {
      if (error instanceof SendError && error.kind === "scope") {
        return;
      }
      throw error;
    }
  }
}
