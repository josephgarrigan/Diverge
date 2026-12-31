// What a client's request frame carries for an image push.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Image } from "../../../../../../shared/containers/request/image.js";
import { some } from "../../../../../../shared/platform.js";

/**
 * Push an image into the caller's Store on the provider: the `Image`
 * — its digest, and the references under which its bytes may be
 * fetched, the same a run names. What the caller comes to own is the
 * digest, and the bytes the provider holds under it, verified; the
 * references are only locators, and a push with none takes the image
 * from the caller, or not at all.
 *
 * Zero or more `blob` answers, one per blob pulled from the caller,
 * then exactly one of `pushed`, `exists`, a refusal and `error`, then
 * the finish.
 *
 * JSON after the tag, as `images.read` and the runs carry an `Image`:
 * its references are absent when there are none.
 */
export const Frame = z.object({
  /** The image to push. */
  image: Image,
  /**
   * The platforms to hold of it: one or more, each once, each a
   * platform string. Each is in the image, or the push is
   * `platform_not_found`; all are fetched and verified, or none; a
   * platform is held whether or not the provider could run it; and for
   * a digest the caller owns already the platforms not held yet are
   * added — `exists` only when every platform named was held.
   */
  platforms: some,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests. See the table in `provider.endpoints`. */
const TAG = 17;

/** The tag, then the frame as JSON. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}

/** The tag checked, then the JSON parsed. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  return Frame.parse(valueOf(rest));
}
