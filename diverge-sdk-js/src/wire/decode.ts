// How a payload's bytes come back out as a type.
//
// Deliberately narrower than "parse": a decoder says which format a
// payload is in, and says it once, beside the type — so a payload
// has exactly one wire form and no caller can pick a different one
// by accident. The bytes handed to a decoder are the payload alone;
// the frame header has already been split off.

import { CHUNK_SIZE, MAX_VALUE_SIZE } from "../limits.js";

/** A decoder: the payload bytes to the value they carry. */
export type Decode<T> = (bytes: Uint8Array) => T;

/** Why a tagged payload could not be read. */
export type DecodeErrorKind = "empty" | "unexpected_tag" | "body" | "too_large";

/**
 * A payload with no tag byte at all, a tag that names no variant of
 * the type being read, a body that would not parse as what the
 * tag promised, or a payload over the limit of what it is
 * (`too_large`), which is not read at all.
 */
export class DecodeError extends Error {
  /** Which. */
  readonly kind: DecodeErrorKind;
  /** The tag read, for `unexpected_tag`. */
  readonly tag: number | undefined;

  constructor(kind: DecodeErrorKind, tag?: number, cause?: unknown) {
    super(
      kind === "empty"
        ? "the payload is empty"
        : kind === "unexpected_tag"
          ? `the tag ${tag} names no variant`
          : kind === "too_large"
            ? "the payload is over the limit of what it is"
            : "the body would not parse",
      cause === undefined ? undefined : { cause },
    );
    this.name = "DecodeError";
    this.kind = kind;
    this.tag = tag;
  }
}

const DECODER = new TextDecoder("utf-8", { fatal: true });

/** The tag byte and the rest; an empty payload is the `empty` error. */
export function splitTag(bytes: Uint8Array): [number, Uint8Array] {
  if (bytes.length === 0) {
    throw new DecodeError("empty");
  }
  return [bytes[0] as number, bytes.subarray(1)];
}

/** `bytes` as UTF-8 text; bytes that are not are the `body` error. */
export function text(bytes: Uint8Array): string {
  try {
    return DECODER.decode(bytes);
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
}

/** `bytes` as one JSON value; anything else is the `body` error. */
export function jsonOf(bytes: Uint8Array): unknown {
  try {
    return JSON.parse(text(bytes));
  } catch (cause) {
    if (cause instanceof DecodeError) {
      throw cause;
    }
    throw new DecodeError("body", undefined, cause);
  }
}

/**
 * The bytes of a frame that carries content, `bytes` the whole of
 * them: refused over `CHUNK_SIZE`, the `too_large` error. Every
 * `decode` of content reads it with this, and so nobody reads more of
 * it than a frame may carry.
 */
export function content(bytes: Uint8Array): Uint8Array {
  if (bytes.length > CHUNK_SIZE) {
    throw new DecodeError("too_large");
  }
  return bytes;
}

/**
 * Whether `bytes`, the whole of a value, is over `MAX_VALUE_SIZE`. What
 * the `decode` of a frame that has a `too_large` asks first: a value
 * over it is read as the `too_large` that should have been sent, so
 * whoever reads the frame handles the two as one.
 */
export function over(bytes: Uint8Array): boolean {
  return bytes.length > MAX_VALUE_SIZE;
}

/** `bytes`, the whole of a value: refused over `MAX_VALUE_SIZE`, the `too_large` error. */
export function value(bytes: Uint8Array): Uint8Array {
  if (over(bytes)) {
    throw new DecodeError("too_large");
  }
  return bytes;
}

/**
 * The JSON value `bytes` are the whole of, refused as `value` does.
 * Every `decode` of the provider's protocol and the container proxy's
 * reads JSON with this. The civilization's answers are read with
 * `jsonOf`: a log's entry may hold two values.
 */
export function valueOf(bytes: Uint8Array): unknown {
  return jsonOf(value(bytes));
}
