// What a begin could not do.

import type { Error as Refusal } from "../../../../../../../shared/error.js";

/** Why a begin did not begin. */
export type ExecuteErrorKind = "send" | "request" | "closed" | "frame" | "unanswered" | "misrouted" | "response" | "refused" | "too_large";

/**
 * A begin that did not happen, or was not answered. `refused` is the
 * proxy's own answer — the connection had begun already, or the
 * container's server refused the arguments — carried as `refusal`,
 * in its own words; `too_large` is its word that what there was to
 * answer with is over `MAX_VALUE_SIZE`; the rest are this end's: the request that would
 * not encode or send, the connection gone, a finish with nothing
 * before it (`unanswered`), a frame this end cannot place, an answer
 * it cannot read.
 */
export class ExecuteError extends globalThis.Error {
  /** Which. */
  readonly kind: ExecuteErrorKind;
  /** The proxy's words, on `refused`. */
  readonly refusal: Refusal | undefined;

  constructor(kind: ExecuteErrorKind, cause?: unknown, refusal?: Refusal) {
    super(`the begin did not begin: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ExecuteError";
    this.kind = kind;
    this.refusal = refusal;
  }
}
