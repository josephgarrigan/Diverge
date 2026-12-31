// A list's answer: a stream kept open.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import type { Change } from "../../../../../../shared/listing/change.js";
import { Request } from "./request.js";

/**
 * A list's answer: a request added, changed or removed, the word that
 * the list is whole, unauthorized, or a failure. First every request
 * pending that is made of the caller, oldest first, the first `count`
 * of them, each as `added`; then exactly one `listed`; then, for the
 * scope's life, every change — one come to be made of the caller
 * added, one answered, taken back, or made of the caller no more
 * removed. The finish follows the client's cancel or exactly one
 * `error`; or the scope is exactly one `unauthorized`, the answer to an
 * account that is one no more.
 */
export const Frame = z.union([
  /** One request made of the caller, listed now and not before. Tag `0`. */
  z.strictObject({ added: Request }),
  /** One request listed already, as it is now, differing from what was last sent. Tag `1`. */
  z.strictObject({ changed: Request }),
  /** One request listed already, pending or made of the caller no more: as it was last sent. Tag `2`. */
  z.strictObject({ removed: Request }),
  /** Every request pending when the scope opened has been sent. Tag `3`. */
  z.literal("listed"),
  /** The authorizer refused the request; nothing changed. Tag `4`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `6`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `7`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `5`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const ADDED = 0;
const CHANGED = 1;
const REMOVED = 2;
const LISTED = 3;
const UNAUTHORIZED = 4;
const UNAUTHORIZED_WITH_ERROR = 6;
const UNAUTHORIZED_WITH_MESSAGE = 7;
const ERROR = 5;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case ADDED:
      return { added: Request.parse(jsonOf(rest)) };
    case CHANGED:
      return { changed: Request.parse(jsonOf(rest)) };
    case REMOVED:
      return { removed: Request.parse(jsonOf(rest)) };
    case LISTED:
      return "listed";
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

/**
 * What this frame tells a listing — a `Change`, for `Listing.push` —
 * or `null` where it tells a listing nothing: unauthorized, or a
 * failure, the answers that end the scope.
 */
export function change(frame: Frame): Change<Request> | null {
  if (frame === "listed") {
    return { kind: "listed" };
  }
  if (frame === "unauthorized") {
    return null;
  }
  if ("added" in frame) {
    return { kind: "added", item: frame.added };
  }
  if ("changed" in frame) {
    return { kind: "changed", item: frame.changed };
  }
  if ("removed" in frame) {
    return { kind: "removed", item: frame.removed };
  }
  return null;
}
