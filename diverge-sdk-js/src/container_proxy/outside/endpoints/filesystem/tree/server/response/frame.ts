// What a server's response frame carries for a tree.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../shared/error.js";
import * as filetree from "../../../../../../../shared/filetree/response/frame.js";

/**
 * One change on the container's filesystem, or the news that the tree
 * cannot be watched. A payload leads with one byte saying which — `0`
 * `filetree`, `1` `error` — and the rest is that variant's own bytes:
 * a filetree frame is postcard's, an error JSON.
 *
 * | the scope ends with | means |
 * |---------------------|-------|
 * | frames, then a finish | the watch ended — the client cancelled, or the proxy is ending |
 * | an `error`, then a finish | the tree could not be watched, or is no longer |
 *
 * A snapshot comes first and may come again — see `shared.filetree`
 * for when. What is an error is only the watch failing to exist: a
 * watcher not made, a root that cannot be watched, a walk that died.
 * Everything short of that — a corner the proxy could not watch — is
 * reported in the tree.
 *
 * Not an alias of the filetree frame: a watch can also fail and a
 * filetree cannot — what a change to a tree looks like is shared, and
 * what can go wrong watching one belongs to this scope.
 */
export const Frame = z.union([
  /** One change on the container's filesystem, a filetree stream over the container's own root. Tag `0`. */
  z.strictObject({ filetree: filetree.Frame }),
  /** A failure. Tag `1`. */
  z.strictObject({ error: Error }),
  /**
   * The tree, or one change to it, is over `MAX_VALUE_SIZE`, and is not
   * sent. The finish follows. Tag `2`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

const FILETREE = 0;
const ERROR = 1;
const TOO_LARGE = 2;

/** The tag, then the filetree frame's postcard or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return "filetree" in frame ? tagged(FILETREE, filetree.encode(frame.filetree)) : tagged(ERROR, json(Error, frame.error));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case FILETREE:
      return { filetree: filetree.decode(rest) };
    case ERROR: {
      const parsed = Error.safeParse(valueOf(rest));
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
