// What goes into a terminal.

import { z } from "zod";
import { type Cancels, scope } from "../../../wire/cancel.js";
import { content, DecodeError, splitTag, valueOf } from "../../../wire/decode.js";
import { json, tagged } from "../../../wire/encode.js";
import { Open } from "./open/open.js";

/** Tag for `stdin`. */
export const STDIN = 0;
/** Tag for `resize`. */
export const RESIZE = 1;
/** Tag for `cancel`. */
export const CANCEL = 2;

/** What a request with this input says of cancels: `cancel` ends its scope, and none of its channels is cancelled apart from it. */
export const CANCELS: Cancels = scope(CANCEL);

/**
 * One thing a caller puts into a terminal: one byte of tag, then the
 * bytes as they are for `stdin`, JSON for `resize`, nothing for
 * `cancel`.
 */
export const Input = z.union([
  /** Tag `0`: bytes written to the terminal, in the order sent. */
  z.strictObject({ stdin: z.custom<Uint8Array>((value) => value instanceof Uint8Array) }),
  /** Tag `1`: the terminal's new size. */
  z.strictObject({ resize: Open }),
  /** Tag `2`: kill the shell. */
  z.literal("cancel"),
]);
export type Input = z.infer<typeof Input>;

/** The input's payload. */
export function encode(input: Input): Uint8Array {
  if (input === "cancel") {
    return tagged(CANCEL);
  }
  return "stdin" in input ? tagged(STDIN, input.stdin) : tagged(RESIZE, json(Open, input.resize));
}

/** An input out of its payload. */
export function decode(bytes: Uint8Array): Input {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case STDIN:
      return { stdin: content(rest) };
    case RESIZE:
      return { resize: Open.parse(valueOf(rest)) };
    case CANCEL:
      return "cancel";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}

/** Input that did not decode: no tag, a tag no variant is, or a size whose JSON did not parse. The shared `DecodeError`. */
export { DecodeError as InputError } from "../../../wire/decode.js";
