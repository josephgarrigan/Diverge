// One piece of a connection's traffic.

import { content } from "../../../../wire/decode.js";

/**
 * pgwire, as one side wrote it, on its way to the other: one type for
 * both halves of a connection, the channel a frame arrives on saying
 * which way it is going. Opaque, because the conduit never parses it,
 * so TLS negotiation and every protocol extension cross untouched; and
 * a stream rather than a message — a Postgres message larger than one
 * frame spans several, and both ends reassemble, as from a socket. No
 * tag: once a channel is open its kind is settled.
 */
export type Frame = Uint8Array;

/** Straight through: pgwire leaves as the bytes it arrived as. */
export function encode(frame: Frame): Uint8Array {
  return frame;
}

/** The bytes, kept: decoding pgwire would mean parsing it. */
export function decode(bytes: Uint8Array): Frame {
  return content(bytes);
}
