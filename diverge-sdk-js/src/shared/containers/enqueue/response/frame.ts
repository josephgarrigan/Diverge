// The answer to an enqueue: the batch's fate.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { Error } from "../../../error.js";

/**
 * One frame, then the finish: what became of the enqueued batch, every
 * message in it alike. A payload leads with one byte saying which; only
 * `error` carries anything after it. The channel stays open until
 * there is a fate, which can come long after the ask, and nothing
 * times it out: every batch gets exactly one of these eventually. Tag
 * `1` is retired.
 */
export const Frame = z.union([
  /** The agent's program has every message of the batch: the loop it started took it, or the loop in flight's program accepted it onto its own queue. Tag `0`. */
  z.literal("delivered"),
  /** The agent refused the batch, or no run could start on it, in the protocol's one error shape. Tag `2`. */
  z.strictObject({ error: Error }),
  /**
   * The agent refused the batch, and its error is over
   * `MAX_VALUE_SIZE`, and is not sent. Tag `3`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

/** Tag for `delivered`. */
export const DELIVERED = 0;
/** Tag for `error`. */
export const ERROR = 2;
/** Tag for `too_large`. */
export const TOO_LARGE = 3;

/** A tag, and — for the error alone — its JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return frame === "delivered" ? tagged(DELIVERED) : tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case DELIVERED:
      return "delivered";
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
