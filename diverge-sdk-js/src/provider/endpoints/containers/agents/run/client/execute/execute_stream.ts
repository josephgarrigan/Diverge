// The agent's conversation, off the run's main stream.

import type { Decoded, Scoped } from "../../../../client/scoped.js";
import * as response from "../../server/response/frame.js";
import type { Event } from "./event.js";

/**
 * One main-stream frame as the run's response frame: a chunk and the
 * two words are items, the provider's error is the end, and the id or
 * a refusal — forbidden after the first response — is read past.
 */
function decode(payload: Uint8Array): Decoded<Event> {
  const frame = response.decode(payload);
  if (frame === "active" || frame === "inactive" || frame === "too_large") {
    return { item: frame };
  }
  if (typeof frame === "string") {
    return "skip";
  }
  if ("chunk" in frame) {
    return { item: { chunk: frame.chunk } };
  }
  if ("error" in frame) {
    return { error: frame.error };
  }
  return "skip";
}

/**
 * Everything the run's main stream says after the id, for as long as
 * the run lives: every chunk the agent produces, and the proxy's word
 * before a loop's first chunk and after its last — each one `Event`.
 *
 * Zero or more events, in the order the provider relayed them; then
 * either the end — the finish, the run over as it should — or exactly
 * one `WaitError` and the end. Every error is terminal, and it is the
 * same ending `ExecuteHandle.wait` reports. Quiet between an
 * `active` and its `inactive` is an agent working, and quiet after
 * an `inactive` is an agent with nothing to say until the next
 * message.
 *
 * This is the main stream's reader: nothing else reads it. A run whose
 * conversation nobody reads stalls its sender, and its end is never
 * heard — `wait` waits for this. A caller that wants the end and not
 * the conversation drains this to the end.
 *
 * Letting go of it before the run's finish — leaving the loop early,
 * or `close` — sends the run's `cancel`, which stops the container,
 * as a let-go of the scope does. A stream read to its end sends
 * nothing.
 */
export class ExecuteStream implements AsyncIterable<Event> {
  readonly #scoped: Scoped;
  #done = false;

  constructor(scoped: Scoped) {
    this.#scoped = scoped;
  }

  /** The next event, or `undefined` at the end; a `WaitError` once, for a stream that ended otherwise. */
  async next(): Promise<Event | undefined> {
    if (this.#done) {
      return undefined;
    }
    try {
      const event = await this.#scoped.read(decode);
      if (event === undefined) {
        this.#done = true;
      }
      return event;
    } catch (error) {
      this.#done = true;
      throw error;
    }
  }

  /** Read nothing more: the main stream is let go of, and the run's cancel sent where it has not ended. */
  close(): void {
    this.#done = true;
    this.#scoped.letGo();
  }

  /** Reading to the end; leaving the loop early closes it. */
  async *[Symbol.asyncIterator](): AsyncIterator<Event> {
    try {
      for (;;) {
        const event = await this.next();
        if (event === undefined) {
          return;
        }
        yield event;
      }
    } finally {
      this.close();
    }
  }
}
