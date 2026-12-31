// The container's activity, off the main stream.

import type { Error as Refusal } from "../../../../../../../shared/error.js";
import type { Receiver } from "../../../../../../../wire/client/receiver.js";
import { MainStream, type StreamFailure } from "../../../../../client/main_stream.js";
import * as response from "../../server/response/frame.js";

/**
 * One word about the container's activity: `active`, an exchange is in
 * flight where none was; `inactive`, the last in flight has been
 * answered. The begin's own frame, less the two that come once and
 * first.
 */
export type Event = "active" | "inactive";

/** Why the activity stopped short of the proxy's finish. */
export type EventsErrorKind = StreamFailure;

/**
 * Why the activity stopped short of the proxy's finish: the connection
 * went away with the scope still open (`closed`); a frame that would
 * not decode (`frame`); a frame that cannot be on a main stream after
 * `begun` (`misrouted`); a response that is not this scope's
 * (`response`); or the proxy ending the scope with an error
 * (`refused`), carried as `refusal`.
 */
export class EventsError extends globalThis.Error {
  /** Which. */
  readonly kind: EventsErrorKind;
  /** The proxy's words, on `refused`. */
  readonly refusal: Refusal | undefined;

  constructor(kind: EventsErrorKind, cause?: unknown, refusal?: Refusal) {
    super(`the activity stopped: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "EventsError";
    this.kind = kind;
    this.refusal = refusal;
  }
}

/**
 * Everything the begin scope's main stream says after `begun`, for as
 * long as the connection lives: the proxy's word whenever an exchange
 * is in flight where none was, and whenever the last in flight has
 * been answered.
 *
 * Zero or more events, then either the end — the proxy finished the
 * scope, which is the proxy ending — or exactly one `EventsError` and
 * the end. Every error is terminal. Told apart so that a proxy that
 * finished is not mistaken for a connection that died. There is no
 * timeout: a quiet stream is a container idle, or one serving.
 * Activity that is not read stalls its sender, and the begin's end is
 * never heard.
 */
export class Events extends MainStream<Event, Refusal, EventsError> {
  constructor(receiver: Receiver<Uint8Array>) {
    super(
      receiver,
      (payload) => {
        const frame = response.decode(payload);
        // Too large is said in the place of `begun`, never after it.
        if (frame === "too_large") {
          return "misrouted";
        }
        if (typeof frame === "string") {
          return { item: frame };
        }
        // `begun` comes once, and it came before this stream existed.
        return "error" in frame ? { refusal: frame.error } : "misrouted";
      },
      (kind, cause, refusal) => new EventsError(kind, cause, refusal),
    );
  }
}
