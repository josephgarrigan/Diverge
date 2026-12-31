// What a server's response frame carries for a container's usage.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { Error } from "../../../error.js";
import { Usage } from "./usage.js";

/**
 * How much of its memory, or of its own disk, a running container is
 * using — which of the two is the channel's to say. A payload leads with
 * one byte — `0` `usage`, `1` `unsupported`, `2` `error` — the first and
 * the last carrying JSON after it. Exactly one, then the finish. As
 * JSON: `{"usage":{"bytes":…}}`, `"unsupported"`, `{"error":…}`.
 */
export const Frame = z.union([
  /** The count, as the provider measured it when it answered. Tag `0`. */
  z.strictObject({ usage: Usage }),
  /** The provider does not hold this count out. Tag `1`. */
  z.literal("unsupported"),
  /** The provider holds the count out and could not take it: why. Tag `2`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** Tag for `usage`. */
export const USAGE = 0;
/** Tag for `unsupported`. */
export const UNSUPPORTED = 1;
/** Tag for `error`. */
export const ERROR = 2;

/** A tag, and — for the count and the error — its JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "unsupported") {
    return tagged(UNSUPPORTED);
  }
  return "usage" in frame ? tagged(USAGE, json(Usage, frame.usage)) : tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case USAGE:
      return { usage: Usage.parse(valueOf(rest)) };
    case UNSUPPORTED:
      return "unsupported";
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
