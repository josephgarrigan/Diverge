// Asking whether an image is held.

import { z } from "zod";
import { valueOf } from "../../../../../wire/decode.js";
import { json } from "../../../../../wire/encode.js";
import { Image } from "../../../request/image.js";

/**
 * The image, as the run request named it — its digest, and the
 * references under which its bytes may be fetched — and deliberately
 * nothing else: the name the caller holds the image under is the
 * caller's to answer. Transparent: exactly the `Image`'s JSON, with
 * nothing around it, `references` absent when there are none — the
 * same value the provider endpoint `images.read` takes.
 */
export const Request = Image;
export type Request = z.infer<typeof Request>;

/** Its JSON, and nothing in front of it: the tag that says which request this is belongs to whichever frame carries it. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** A request out of its JSON; JSON that is not one is the `body` error, or zod's. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
