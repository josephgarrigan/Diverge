// An info's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../wire/decode.js";
import { Error } from "../../../../../shared/error.js";
import { Info } from "./info.js";

/**
 * An info's answer: what the civilization is, unauthorized, or a failure.
 * Served here, it is always `info`; `unauthorized` and `error` are a
 * relay's — one the account may not use, or one that failed.
 */
export const Frame = z.union([
  /** What the civilization is: its version. Tag `0`. */
  z.strictObject({ info: Info }),
  /** The authorizer refused the request; nothing changed. Tag `1`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `3`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `4`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `2`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const INFO = 0;
const UNAUTHORIZED = 1;
const UNAUTHORIZED_WITH_ERROR = 3;
const UNAUTHORIZED_WITH_MESSAGE = 4;
const ERROR = 2;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case INFO:
      return { info: Info.parse(jsonOf(rest)) };
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
