// A piece of the file being read.

import { content } from "../../../../wire/decode.js";

/**
 * A piece of the file: bytes and nothing else — no tag, because a read
 * channel carries one kind of traffic from the first byte to the last.
 * It ends with a finish, and only with a finish: there is no
 * `complete` and no failure in the payload. A file written underneath
 * the reader can tear silently, and no length is stated anywhere,
 * since a length up front is a promise about a number that has already
 * moved. Identical to a `write_bytes` piece, which is what makes piping
 * a read into a write cost nothing.
 */
export type Frame = Uint8Array;

/** The bytes, as they are. */
export function encode(frame: Frame): Uint8Array {
  return frame;
}

/** The bytes, as they are. */
export function decode(bytes: Uint8Array): Frame {
  return content(bytes);
}
