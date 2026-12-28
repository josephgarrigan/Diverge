// The frames a family encodes for the shared machinery.

import type { Error } from "../../../../shared/error.js";

/**
 * Four encoders a scope's `execute` hands the shared serving loop,
 * because each family's channel frames are its own, byte-identical to
 * its siblings' but stated in its own module.
 *
 * Every function answers `undefined` when the frame would not
 * encode, which the machinery treats as an answer it cannot give: a
 * Postgres dial declined, a write ended without its content.
 */
export interface Encoders {
  /** The caller's half of a civilization connection, by the id the provider announced: the family's own channel request. */
  readonly civilization_half: (connectionId: number) => Uint8Array | undefined;
  /** The caller's half of a database connection: the family's `postgres` channel request. */
  readonly postgres_half: (connectionId: number) => Uint8Array | undefined;
  /** One piece of a write's content: the family's `write_bytes` `body` channel response. */
  readonly write_body: (piece: Uint8Array) => Uint8Array | undefined;
  /** A write's content ending in failure: the family's `write_bytes` `error` channel response. */
  readonly write_error: (error: Error) => Uint8Array | undefined;
}

/** One frame's bytes, or `undefined` for one that would not encode. */
export function encoded<T>(encode: (frame: T) => Uint8Array, frame: T): Uint8Array | undefined {
  try {
    return encode(frame);
  } catch {
    return undefined;
  }
}
