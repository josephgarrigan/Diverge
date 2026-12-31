// What a send can fail with.

import { MAX_VALUE_SIZE } from "../../limits.js";
import type { Ended } from "../credit.js";
import { over } from "../decode.js";

/** Why a frame could not be sent. */
export type SendErrorKind = "connection" | "scope" | "too_large";

/**
 * The write failed — the socket is closed or refused the message,
 * and a socket that has errored is done, so this is a reason to stop
 * rather than retry; or the reading half is gone with it, which is the
 * same news from the other end — or the scope a channel was asked on
 * is not open: a scope ends when its finish arrives, or when this end
 * sent its cancel, and that can happen between reading the last
 * response and asking for a channel, so it is an answer rather than a
 * bug; or a request carries more than `MAX_VALUE_SIZE` (`too_large`),
 * and nothing was sent. The Rust's other kinds are one here: its `Router` is this
 * package's `connection`, as the proxy's refusal names it too.
 */
export class SendError extends Error {
  /** Which. */
  readonly kind: SendErrorKind;

  constructor(kind: SendErrorKind, cause?: unknown) {
    super(SendError.#says(kind), cause === undefined ? undefined : { cause });
    this.name = "SendError";
    this.kind = kind;
  }

  static #says(kind: SendErrorKind): string {
    switch (kind) {
      case "connection":
        return "the frame could not be written";
      case "scope":
        return "the scope is not open";
      case "too_large":
        return `the request is over ${MAX_VALUE_SIZE} bytes, so nothing was sent`;
    }
  }

  /** Rejects a request that carries more than one value may be, past its tag. */
  static sendable(payload: Uint8Array): void {
    if (over(payload.subarray(1))) {
      throw new SendError("too_large");
    }
  }

  /** A window's ending, as a send's: the scope's, or the connection's. */
  static ended(ended: Ended): SendError {
    return new SendError(ended === "connection" ? "connection" : "scope");
  }
}
