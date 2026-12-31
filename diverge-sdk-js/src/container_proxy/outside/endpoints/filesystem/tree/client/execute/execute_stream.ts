// The container's tree, as a stream.

import type { Error as Refusal } from "../../../../../../../shared/error.js";
import type * as filetree from "../../../../../../../shared/filetree/response/frame.js";
import type { Receiver } from "../../../../../../../wire/client/receiver.js";
import { MainStream, type StreamFailure } from "../../../../../client/main_stream.js";
import * as response from "../../server/response/frame.js";

/** Why the stream stopped short of the proxy's finish. */
export type ExecuteStreamErrorKind = StreamFailure;

/**
 * Why the stream stopped short of the proxy's finish: the connection
 * went away with the scope still open (`closed`); a frame that would
 * not decode (`frame`); a frame that cannot be on a main stream
 * (`misrouted`); a response that is not this scope's (`response`); or
 * the tree could not be watched, or is no longer (`refused`), in the
 * proxy's own words; or the tree, or one change to it, is over
 * `MAX_VALUE_SIZE` (`too_large`).
 */
export class ExecuteStreamError extends globalThis.Error {
  /** Which. */
  readonly kind: ExecuteStreamErrorKind;
  /** The proxy's words, on `refused`. */
  readonly refusal: Refusal | undefined;

  constructor(kind: ExecuteStreamErrorKind, cause?: unknown, refusal?: Refusal) {
    super(`the tree stream stopped: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ExecuteStreamError";
    this.kind = kind;
    this.refusal = refusal;
  }
}

/**
 * What the proxy sends on the scope: zero or more filetree frames — a
 * snapshot, then every change — then the end, the proxy's finish, or
 * exactly one error and the end. Every error is terminal. There is no
 * timeout: a quiet scope is a scope still running. Letting go of it
 * before its finish sends the tree's cancel.
 */
export class ExecuteStream extends MainStream<filetree.Frame, Refusal, ExecuteStreamError> {
  constructor(receiver: Receiver<Uint8Array>) {
    super(
      receiver,
      (payload) => {
        const frame = response.decode(payload);
        if (frame === "too_large") {
          return "too_large";
        }
        return "filetree" in frame ? { item: frame.filetree } : { refusal: frame.error };
      },
      (kind, cause, refusal) => new ExecuteStreamError(kind, cause, refusal),
    );
  }
}
