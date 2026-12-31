// What a server's response frame carries for an expose url.

import { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../wire/encode.js";

/** The base URL of one identity, as the provider answers it. */
export const Url = z.object({
  /** The base URL: an absolute `http` or `https` URL that does not end with `/` and has no query and no fragment. */
  url: z.string(),
});
export type Url = z.infer<typeof Url>;

/**
 * An expose url's answer: the base URL, or the refusal. A payload
 * leads with one byte saying which, and the rest is the `Url` as
 * JSON, or nothing for `unsupported`.
 *
 * | the scope | means |
 * |-----------|-------|
 * | a URL, then a finish | the base URL of the caller's identity |
 * | unsupported, then a finish | the provider does not expose |
 */
export const Frame = z.union([
  /** The base URL of the identity the connection is authorized under. Tag `0`. */
  z.strictObject({ url: Url }),
  /** Refused: the provider does not state the `expose` capability. Tag `1`. */
  z.literal("unsupported"),
]);
export type Frame = z.infer<typeof Frame>;

const URL = 0;
const UNSUPPORTED = 1;

/** The tag, then the `Url` as JSON, or nothing. */
export function encode(frame: Frame): Uint8Array {
  return frame === "unsupported" ? tagged(UNSUPPORTED) : tagged(URL, json(Url, frame.url));
}

/** A frame out of its payload. A tag that names no variant is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case URL:
      return { url: Url.parse(valueOf(rest)) };
    case UNSUPPORTED:
      return "unsupported";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
