// What a terminal starts at.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";

/**
 * Start a terminal this many characters wide and this many lines
 * tall: what programs lay their output out to, until a `Resize`.
 */
export const Open = z.object({
  /** Characters across a line. */
  cols: z.number().int().min(0).max(65535),
  /** Lines down the screen. */
  rows: z.number().int().min(0).max(65535),
});
export type Open = z.infer<typeof Open>;

/** The size as JSON, as the Rust writes it. */
export function encode(open: Open): Uint8Array {
  return json(Open, open);
}

/** The size out of its JSON. */
export function decode(bytes: Uint8Array): Open {
  return Open.parse(valueOf(bytes));
}
