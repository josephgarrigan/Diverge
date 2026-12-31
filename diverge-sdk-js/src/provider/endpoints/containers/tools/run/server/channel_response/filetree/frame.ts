// One change on the container's filesystem, or the news that the
// tree cannot be watched.
//
// A payload leads with one byte saying which — `0` for `filetree`,
// `1` for `error` — and the rest is that variant's own bytes: a
// `shared.filetree` frame in postcard, over the container's own root
// (one snapshot, then one frame per change, as the proxy's tree
// carries it, relayed), or the error's JSON. Frames, then a finish: the
// watch ended; an `error`, then a finish: the tree could not be
// watched, or is no longer. A snapshot comes first and may come again.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../../shared/error.js";
import * as filetree from "../../../../../../../../shared/filetree/response/frame.js";

export const Frame = z.union([
  z.strictObject({ filetree: filetree.Frame }),
  /** A failure: the provider's word, as JSON. Tag `1`. */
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

/** The tag, then the variant's own bytes, or the error's JSON. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return "error" in frame ? tagged(ERROR, json(Error, frame.error)) : tagged(FILETREE, filetree.encode(frame.filetree));
}

/** The frame out of its payload: an empty one, a tag that is neither, or a body that does not read is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  try {
    switch (tag) {
      case FILETREE:
        return { filetree: filetree.decode(rest) };
      case ERROR:
        return { error: Error.parse(valueOf(rest)) };
      case TOO_LARGE:
        return "too_large";
    }
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
  throw new DecodeError("unexpected_tag", tag);
}
