// What closing a session produced.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { ErrorData } from "../../error_data.js";

/**
 * The session is closed, or the reason it could not be. A payload
 * leads with one byte saying which — `0` for `closed`, `1` for
 * `error` — and the rest is that variant's own bytes:
 *
 * 1. `closed` is the tag alone: nothing follows it.
 * 2. `error` is the tag and then the server's error JSON, as every
 *    other MCP exchange's error is — what is relayed is the MCP side's
 *    failure, not the provider's.
 * 3. One frame answers the channel, then the finish.
 */
export const Frame = z.union([
  /** The session is closed, or was never open. Tag `0`. */
  z.literal("closed"),
  /** It could not be closed. Tag `1`. */
  z.strictObject({ error: ErrorData }),
  /**
   * The error there was to answer with is over
   * `MAX_VALUE_SIZE`, and is not sent. Whoever reads it answers an MCP
   * error for it: see `shared.mcp.tooLarge`. Tag `2`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

/** Tag for `closed`. */
export const CLOSED = 0;
/** Tag for `error`. */
export const ERROR = 1;
/** Tag for `too_large`. */
export const TOO_LARGE = 2;

/** The tag, and the error's JSON after it where there is one. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return frame === "closed" ? tagged(CLOSED) : tagged(ERROR, json(ErrorData, frame.error));
}

/** A frame out of its payload. Whatever follows `closed`'s tag is ignored. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case CLOSED:
      return "closed";
    case ERROR: {
      const parsed = ErrorData.safeParse(valueOf(rest));
      if (!parsed.success) {
        throw new DecodeError("body", undefined, parsed.error);
      }
      return { error: parsed.data };
    }
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
