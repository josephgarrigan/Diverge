// What one frame of a command's stream carries.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { Error } from "../../../error.js";

/** Tag for `stdout`. */
export const STDOUT = 0;
/** Tag for `stderr`. */
export const STDERR = 1;
/** Tag for `exited`. */
export const EXITED = 2;
/** Tag for `signaled`. */
export const SIGNALED = 3;
/** Tag for `error`. */
export const ERROR = 4;

const bytes = z.custom<Uint8Array>((value) => value instanceof Uint8Array);
const i32 = z.number().int().min(-0x80000000).max(0x7fffffff);

/**
 * One frame of a command's stream, in the order `exec` states: one
 * byte of tag, then the variant's own — the bytes as they are for
 * stdout and stderr, JSON for the rest. Stdout and stderr per read,
 * then exactly one `exited` or `signaled`, last; or a lone `error`
 * for a command that never ran.
 */
export const Frame = z.union([
  /** Tag `0`: one read of the command's stdout. */
  z.strictObject({ stdout: bytes }),
  /** Tag `1`: one read of its stderr. */
  z.strictObject({ stderr: bytes }),
  /** Tag `2`: it exited, with this code. Last. */
  z.strictObject({ exited: i32 }),
  /** Tag `3`: a signal ended it, this one. Last. */
  z.strictObject({ signaled: i32 }),
  /** Tag `4`: it never ran, and why. The only frame. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** A `Frame` that owns its bytes. In this package every frame does, so the two are one type. */
export type Owned = Frame;

/** The frame's payload: its tag, then the bytes or the JSON. */
export function encode(frame: Frame): Uint8Array {
  if ("stdout" in frame) {
    return tagged(STDOUT, frame.stdout);
  }
  if ("stderr" in frame) {
    return tagged(STDERR, frame.stderr);
  }
  if ("exited" in frame) {
    return tagged(EXITED, json(i32, frame.exited));
  }
  if ("signaled" in frame) {
    return tagged(SIGNALED, json(i32, frame.signaled));
  }
  return tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(payload: Uint8Array): Frame {
  const [tag, rest] = splitTag(payload);
  switch (tag) {
    case STDOUT:
      return { stdout: content(rest) };
    case STDERR:
      return { stderr: content(rest) };
    case EXITED:
      return { exited: i32.parse(valueOf(rest)) };
    case SIGNALED:
      return { signaled: i32.parse(valueOf(rest)) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
