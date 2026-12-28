// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/**
 * A delete's answer: the identity is gone, no identity is the one named,
 * forbidden, the identity is in use or is one that is not deleted here, or a
 * failure. Exactly one per scope, before the finish.
 */
export const Frame = z.union([
  /** The identity is gone from the civilization's database, with its key and its tags. Tag `0`. */
  z.literal("deleted"),
  /** No identity is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The account the request is served for holds no grant allowing it; nothing changed. Tag `2`. */
  z.literal("forbidden"),
  /** The identity is a file on the civilization's host and not in its database: it is removed there. Nothing changed. Tag `4`. */
  z.literal("filesystem"),
  /** The identity is the civilization's own, which is not deleted; nothing changed. Tag `5`. */
  z.literal("own"),
  /** A record of a remote civilization names the identity as our account there: the record is deleted first. Nothing changed. Tag `6`. */
  z.literal("in_use"),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const FORBIDDEN = 2;
const ERROR = 3;
const FILESYSTEM = 4;
const OWN = 5;
const IN_USE = 6;

/**
 * A frame out of its payload: the tag byte, then the error's value for a
 * failure. A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return "deleted";
    case NOT_FOUND:
      return "not_found";
    case FORBIDDEN:
      return "forbidden";
    case FILESYSTEM:
      return "filesystem";
    case OWN:
      return "own";
    case IN_USE:
      return "in_use";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
