// What a blob ask names.

import { z } from "zod";
import { valueOf } from "../../../../../wire/decode.js";
import { json } from "../../../../../wire/encode.js";

/**
 * The digest, and deliberately nothing else: no offset and no length,
 * and no name, because a blob is identified by its digest.
 */
export const Request = z.object({
  /** The blob's digest, `<algorithm>:<hex>`. */
  digest: z.string(),
});
export type Request = z.infer<typeof Request>;

/** Its JSON, and nothing in front of it: the tag that says which ask belongs to whichever frame carries it. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** The ask out of its JSON, with nothing in front of it: what a side answering the ask reads. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
