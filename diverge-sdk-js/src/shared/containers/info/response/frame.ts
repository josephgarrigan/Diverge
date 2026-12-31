// What an info channel answers.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../wire/decode.js";
import { json, serdeJson, tagged, utf8 } from "../../../../wire/encode.js";
import { Error } from "../../../error.js";
import { Document, members } from "../document.js";

/**
 * The image's document, that it ships none, why it could not be
 * read, or that it is too large to be. Exactly one is sent on an `info` channel of an `images.read`
 * scope, and the finish follows it.
 */
export const Frame = z.union([
  /** The image's `/.diverge/DIVERGE.md`, parsed. Tag `0`. */
  z.strictObject({ info: Document }),
  /** The image ships no `/.diverge/DIVERGE.md`, or it is not a regular file. Tag `1`. */
  z.literal("missing"),
  /** A failure: the file is not a document, or the image could not be read. Tag `2`. */
  z.strictObject({ error: Error }),
  /** The file is larger than `MAX_BYTES`, 1048576 bytes: measured, and none of it read or answered. Tag `3`. */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

const INFO = 0;
const MISSING = 1;
const ERROR = 2;
const TOO_LARGE = 3;

/**
 * The frame's payload: the tag byte, then, for the document, its JSON
 * — `type` first, then its members in the Rust's order, a `false` one
 * left out, as serde writes the Rust's `Document`; for an error, its
 * JSON; for `missing` and `too_large`, nothing.
 */
export function encode(frame: Frame): Uint8Array {
  if (frame === "missing") {
    return tagged(MISSING);
  }
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  if ("info" in frame) {
    return tagged(INFO, utf8(serdeJson({ type: frame.info.type, ...members(frame.info), body: frame.info.body })));
  }
  return tagged(ERROR, json(Error, frame.error));
}

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised. A tag that names no variant
 * is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case INFO:
      return { info: Document.parse(valueOf(rest)) };
    case MISSING:
      return "missing";
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
