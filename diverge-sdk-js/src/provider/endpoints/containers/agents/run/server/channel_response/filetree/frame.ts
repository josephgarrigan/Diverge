// What a server's channel response frame carries on a filetree
// channel.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";
import * as filetree from "../../../../../../../../shared/filetree/response/frame.js";

/**
 * One change on the container's filesystem, or the news that the tree
 * cannot be watched.
 *
 * A payload leads with one byte saying which — `0` for `filetree`,
 * `1` for `error` — and the rest is that variant's own bytes: a
 * `shared.filetree` frame over the container's own root, in postcard,
 * which is the stream the proxy's `filesystem.tree` carries, relayed;
 * or the error's JSON, since an arbitrary value cannot come back out
 * of postcard at all.
 *
 * | the channel ends with | means |
 * |-----------------------|-------|
 * | frames, then a finish | the watch ended — the scope did, or the container |
 * | an `error`, then a finish | the tree could not be watched, or is no longer |
 *
 * A snapshot comes first and may come again — see `shared.filetree`
 * for when.
 */
export const Frame = z.union([
  /** One change on the container's filesystem. Tag `0`. */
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

/** The tag, then the postcard frame or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return "filetree" in frame ? tagged(FILETREE, filetree.encode(frame.filetree)) : tagged(ERROR, json(Error, frame.error));
}

/** The frame out of its payload; a tag that names neither is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case FILETREE:
      return { filetree: filetree.decode(rest) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
