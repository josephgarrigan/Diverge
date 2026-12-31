// What a server's response frame carries for a generation request.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../wire/decode.js";
import { json, tagged } from "../../../../../wire/encode.js";
import { Generation } from "../../generation.js";

/**
 * What a stale statement is answered with: the generation it was
 * compared with, which the one stated is less than:
 * `{"generation":"1766200000000000"}`.
 */
export const Stale = z.object({
  /** The greatest generation any other connection of the identity is in. */
  generation: Generation,
});
export type Stale = z.infer<typeof Stale>;

/**
 * A generation request's answer: taken, or stale. A payload leads
 * with one byte saying which — `0` for `current`, `1` for `stale` —
 * and the rest is nothing for `current`, or the `Stale` as JSON.
 *
 * | the scope | means |
 * |-----------|-------|
 * | current, then a finish | the connection is in the generation it stated; every other connection of the identity in a lesser one is told to end |
 * | stale, then a finish | another connection of the identity is in a greater generation; the provider ends the connection |
 * | a finish alone | the connection is ending already, and nothing was judged |
 */
export const Frame = z.union([
  /** The generation stated is taken. Tag `0`. Carries nothing. Sent first and alone, and the finish follows it. */
  z.literal("current"),
  /** The generation stated is less than that of another connection of the identity. Tag `1`. Sent first and alone; the finish follows it, and the provider ends the connection. */
  z.strictObject({ stale: Stale }),
]);
export type Frame = z.infer<typeof Frame>;

const CURRENT = 0;
const STALE = 1;

/** The tag alone, or the tag, then the `Stale` as JSON. */
export function encode(frame: Frame): Uint8Array {
  return frame === "current" ? tagged(CURRENT) : tagged(STALE, json(Stale, frame.stale));
}

/** A frame out of its payload. A tag that is neither of this frame's two is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case CURRENT:
      return "current";
    case STALE:
      return { stale: Stale.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
