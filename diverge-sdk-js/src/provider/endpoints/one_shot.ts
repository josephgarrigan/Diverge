// The provider's one-answer exchanges, as their Rust performs
// them: the answer that is the request's success comes back as its
// value, and every other answer — a refusal the provider gave — is
// thrown as the endpoint's `ExecuteError`, beside the absence of an
// answer. Not a barrel's: each endpoint's `execute` imports it by path
// and states its own error kinds over it.

import type { Decode, Encode } from "../../wire/index.js";
import type { Handle } from "../../wire/client/handle.js";
import { OneShotError, type OneShotErrorKind } from "../../civilization/client/error.js";
import * as one_shot from "../../civilization/client/one_shot.js";

/**
 * A one-answer exchange that did not succeed: the machinery's kinds, as a
 * one-answer exchange's (`OneShotErrorKind`), or one of the endpoint's own
 * refusals, `K` — `unsupported`, or a `provider` or `refused` carrying the
 * provider's error — whose value is `refusal`.
 */
export class ExecuteError<K extends string = never> extends Error {
  /** Which. */
  readonly kind: OneShotErrorKind | K;
  /** What the refusal carried, where it carried anything. */
  readonly refusal: unknown;

  constructor(kind: OneShotErrorKind | K, cause?: unknown, refusal?: unknown) {
    super(`the exchange did not succeed: ${kind}`, cause === undefined ? undefined : { cause });
    this.name = "ExecuteError";
    this.kind = kind;
    this.refusal = refusal;
  }
}

/** How an answer settles: the success's value, or the refusal's kind and what it carried. */
export type Settle<F, T, K extends string> = (frame: F) => { readonly value: T } | { readonly kind: K; readonly refusal?: unknown };

/**
 * Send `request`, read its one answer, and settle it: the value of a
 * success, or the `ExecuteError` of a refusal or of no answer.
 */
export async function execute<Q, F, T, K extends string>(
  handle: Handle,
  request: Q,
  encode: Encode<Q>,
  decode: Decode<F>,
  settle: Settle<F, T, K>,
): Promise<T> {
  let frame: F;
  try {
    frame = await one_shot.execute(handle, request, encode, decode);
  } catch (error) {
    if (error instanceof OneShotError) {
      throw new ExecuteError<K>(error.kind, error.cause);
    }
    throw error;
  }
  const settled = settle(frame);
  if ("value" in settled) {
    return settled.value;
  }
  throw new ExecuteError<K>(settled.kind, undefined, settled.refusal);
}
