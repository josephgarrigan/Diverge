// What goes into a frontend request after its head.

import { z } from "zod";
import { type Cancels, scope } from "../../../wire/cancel.js";
import { content, DecodeError, splitTag } from "../../../wire/decode.js";
import { tagged } from "../../../wire/encode.js";

/** Tag for `body`. */
export const BODY = 0;
/** Tag for `end`. */
export const END = 1;
/** Tag for `cancel`. */
export const CANCEL = 2;

/** What a request with this input says of cancels: `cancel` ends its scope, and none of its channels is cancelled apart from it. */
export const CANCELS: Cancels = scope(CANCEL);

/**
 * One thing a caller puts into a frontend request: one byte of tag,
 * then the bytes as they are for `body`, nothing for the rest.
 */
export const Input = z.union([
  /** Tag `0`: a piece of the request's body, or, after a `101`, of what the page sends. */
  z.strictObject({ body: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** Tag `1`: the body is done. */
  z.literal("end"),
  /** Tag `2`: drop the request. */
  z.literal("cancel"),
]);
export type Input = z.infer<typeof Input>;

/** The input's payload. */
export function encode(input: Input): Uint8Array {
  return input === "end" ? tagged(END) : input === "cancel" ? tagged(CANCEL) : tagged(BODY, input.body);
}

/** An input out of its payload: `InputError` is `DecodeError` here, `empty` or `unexpected_tag`. */
export function decode(bytes: Uint8Array): Input {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BODY:
      return { body: content(rest) };
    case END:
      return "end";
    case CANCEL:
      return "cancel";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}

/** Input that did not decode: no tag, or a tag no variant is. The shared `DecodeError`. */
export { DecodeError as InputError } from "../../../wire/decode.js";
