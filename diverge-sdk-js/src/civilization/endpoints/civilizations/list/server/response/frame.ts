// A list's answer: a stream kept open.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import type { Change } from "../../../../../../shared/listing/change.js";
import { Civilization } from "./civilization.js";

/**
 * A list's answer: a civilization added, changed or removed, the word that
 * the list is whole, unauthorized, or a failure. First every one that
 * matches, oldest first, the first `count` of them, each as `added`;
 * then exactly one `listed`; then, for the scope's life, every
 * change: a civilization come to match as `added`, one that matches still
 * and differs from what was last sent as `changed`, one that matches
 * no more as `removed`. The finish follows the client's cancel or
 * exactly one `error`; or the scope is exactly one `unauthorized`.
 */
export const Frame = z.union([
  /** One civilization that matches, listed now and not before. Tag `0`. */
  z.strictObject({ added: Civilization }),
  /** One civilization listed already, as it is now, differing from what was last sent. Tag `1`. */
  z.strictObject({ changed: Civilization }),
  /** One civilization listed already, matching no more: as it was last sent. Tag `2`. */
  z.strictObject({ removed: Civilization }),
  /** Every civilization that matched when the scope opened has been sent. A client that wants the list once cancels here; one that watches reads on. Tag `3`. */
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
      return { added: Civilization.parse(jsonOf(rest)) };
    case CHANGED:
      return { changed: Civilization.parse(jsonOf(rest)) };
    case REMOVED:
      return { removed: Civilization.parse(jsonOf(rest)) };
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
export function change(frame: Frame): Change<Civilization> | null {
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
