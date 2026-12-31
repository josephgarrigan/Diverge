// What a client's request frame carries for a generation request.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../wire/decode.js";
import { json, tagged } from "../../../../../wire/encode.js";
import { Generation } from "../../generation.js";

/**
 * State the generation this connection is in. One JSON object behind
 * the tag, of exactly one member, the `generation`:
 * `{"generation":"1766200000000000"}`. See
 * `provider.endpoints.generation` for what the provider does with it.
 */
export const Frame = z.object({
  /** The generation: a string of ASCII digits, as `Generation` states. */
  generation: Generation,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests; see the table in `provider.endpoints`. */
const TAG = 24;

/** The tag, then the frame as JSON. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}

/**
 * The request out of its payload. No bytes at all is the `empty`
 * error, a tag naming another request `unexpected_tag`, and JSON that
 * is not an object with a `generation`, or a `generation` that is not
 * digits, does not parse.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  return Frame.parse(valueOf(rest));
}
