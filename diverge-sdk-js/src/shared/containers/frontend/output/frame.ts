// What comes back from a frontend request.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { Error } from "../../../error.js";
import { Head } from "./head.js";

/** Tag for `head`. */
export const HEAD = 0;
/** Tag for `body`. */
export const BODY = 1;
/** Tag for `error`. */
export const ERROR = 2;

/**
 * One frame of a frontend request's output: one byte of tag, then JSON
 * for `head` and `error`, the bytes as they are for `body`. Exactly one
 * `head`, then any number of `body`; or a lone `error`.
 */
export const Frame = z.union([
  /** Tag `0`: the response's head. First, and once. */
  z.strictObject({ head: Head }),
  /** Tag `1`: a piece of the response's body, or, after a `101`, of what the program sends. */
  z.strictObject({ body: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** Tag `2`: no response, and why; or, after a head, the body broken off. Last. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** A `Frame` that owns its bytes. In this package every frame does, so the two are one type. */
export type Owned = Frame;

/** The frame's payload. */
export function encode(frame: Frame): Uint8Array {
  if ("head" in frame) {
    return tagged(HEAD, json(Head, frame.head));
  }
  if ("body" in frame) {
    return tagged(BODY, frame.body);
  }
  return tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case HEAD:
      return { head: Head.parse(valueOf(rest)) };
    case BODY:
      return { body: content(rest) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
