// The agent's conversation, off the main stream.

import type { Error as Refusal } from "../../../../../../../shared/error.js";
import type { Receiver } from "../../../../../../../wire/client/receiver.js";
import { MainStream, type StreamFailure } from "../../../../../client/main_stream.js";
import * as response from "../../server/response/frame.js";

/**
 * One thing the conversation says: a chunk of the agent's, within a
 * loop; `active`, a loop began — the agent's server took the message
 * and is working, and every chunk until the matching `inactive` is
 * this loop's; or `inactive`, a loop ended, however it ended, and the
 * agent is quiet until the next message; or `too_large`, one chunk
 * over `MAX_VALUE_SIZE`, which was not sent, and the conversation goes
 * on. The begin's own frame, less
 * the two that come once and first.
 */
export type ChunkEvent = Exclude<response.Frame, "begun" | { readonly error: unknown }>;

/** Why the conversation stopped short of the proxy's finish. */
export type ChunksErrorKind = StreamFailure;

/**
 * Why the conversation stopped short of the proxy's finish: the
 * connection went away with the scope still open (`closed`); a frame
 * that would not decode (`frame`); a frame that cannot be on a main
 * stream after `begun` (`misrouted`); a response that is not this
 * scope's (`response`); or the proxy ending the scope with an error
 * (`refused`), carried as `refusal`.
 */
export class ChunksError extends globalThis.Error {
  /** Which. */
  readonly kind: ChunksErrorKind;
  /** The proxy's words, on `refused`. */
  readonly refusal: Refusal | undefined;

  constructor(kind: ChunksErrorKind, cause?: unknown, refusal?: Refusal) {
    super(`the conversation stopped: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ChunksError";
    this.kind = kind;
    this.refusal = refusal;
  }
}

/**
 * Everything the begin scope's main stream says after `begun`, for as
 * long as the connection lives: every chunk the agent produces, and
 * the proxy's word before a loop's first chunk and after its last.
 *
 * Zero or more events, then either the end — the proxy finished the
 * scope, which is the proxy ending — or exactly one `ChunksError` and
 * the end. Every error is terminal. There is no timeout: a quiet
 * conversation is an agent with nothing to say, or one working. A
 * conversation that is not read stalls its sender.
 */
export class Chunks extends MainStream<ChunkEvent, Refusal, ChunksError> {
  constructor(receiver: Receiver<Uint8Array>) {
    super(
      receiver,
      (payload) => {
        const frame = response.decode(payload);
        // `begun` comes once, and it came before this stream existed.
        if (frame === "begun") {
          return "misrouted";
        }
        return typeof frame === "object" && "error" in frame ? { refusal: frame.error } : { item: frame };
      },
      (kind, cause, refusal) => new ChunksError(kind, cause, refusal),
    );
  }
}
