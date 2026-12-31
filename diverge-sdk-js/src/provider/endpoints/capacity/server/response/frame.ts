// What a server's response frame carries for a capacity request.

import { z } from "zod";
import { valueOf } from "../../../../../wire/decode.js";
import { json } from "../../../../../wire/encode.js";

/**
 * How much the caller may still use: three counts of bytes, each the
 * most of its resource the caller could use up as of the instant of
 * the answer, as the provider allots it. Nothing is set aside by
 * answering. Every member is sent; a caller reads what the
 * capabilities allow — `images_disk` only where `images.store` is,
 * `container_memory` and `container_disk` only where `containers`
 * is. On the provider's wire the struct as JSON and nothing in front of it.
 */
export const Frame = z.looseObject({
  /** The bytes the caller could still add to the Store by a push. */
  images_disk: z.number().int().nonnegative(),
  /** The bytes of memory a container run of the caller could still reserve. */
  container_memory: z.number().int().nonnegative(),
  /** The bytes of overlay disk a container run of the caller could still reserve: what remains of the provider's container overlay cap after every running container's `disk`. */
  container_disk: z.number().int().nonnegative(),
});
export type Frame = z.infer<typeof Frame>;

/** The struct as JSON, and nothing in front of it. */
export function encode(frame: Frame): Uint8Array {
  return json(Frame, frame);
}

/** The frame out of its payload: the JSON, parsed by the schema. */
export function decode(bytes: Uint8Array): Frame {
  return Frame.parse(valueOf(bytes));
}
