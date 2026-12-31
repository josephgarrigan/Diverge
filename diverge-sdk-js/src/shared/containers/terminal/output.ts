// What comes out of a terminal.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../wire/decode.js";
import { json, tagged } from "../../../wire/encode.js";
import { Error } from "../../error.js";

/** Tag for `stdout`. */
export const STDOUT = 0;
/** Tag for `exited`. */
export const EXITED = 1;
/** Tag for `signaled`. */
export const SIGNALED = 2;
/** Tag for `error`. */
export const ERROR = 3;

const i32 = z.number().int().min(-0x80000000).max(0x7fffffff);

/**
 * One frame of a terminal's output: one byte of tag, then the bytes as
 * they are for `stdout`, JSON for the rest. `stdout` per read of the
 * terminal, then exactly one `exited` or `signaled`; or a lone `error`
 * when no shell could start.
 */
export const Frame = z.union([
  /** Tag `0`: one read of the terminal — stdout and stderr together. */
  z.strictObject({ stdout: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** Tag `1`: the shell exited, with this code. Last. */
  z.strictObject({ exited: i32 }),
  /** Tag `2`: a signal ended it, this one. Last. */
  z.strictObject({ signaled: i32 }),
  /** Tag `3`: no shell started, and why. The only frame. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** A `Frame` that owns its bytes. In this package every frame does, so the two are one type. */
export type Owned = Frame;

/** The frame's payload. */
export function encode(frame: Frame): Uint8Array {
  if ("stdout" in frame) {
    return tagged(STDOUT, frame.stdout);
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
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case STDOUT:
      return { stdout: content(rest) };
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
