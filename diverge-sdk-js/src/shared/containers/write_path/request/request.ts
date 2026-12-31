// One file to write.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";

/**
 * Write one file into the container. Carries no content: this opens
 * the exchange, names its destination and labels it; the provider asks
 * for the bytes on a channel of its own (`write_bytes`). No offset and
 * no length: a write replaces whatever is at the path, whole.
 */
export const Request = z.object({
  /**
   * What this write is called, chosen by whoever asked for it and
   * quoted back in the `write_bytes` request that asks for the content:
   * the client's to keep unique among the writes it has open.
   */
  write_id: z.number().int().min(0).max(0xffffffff),
  /** The destination, as path components from the container's root. */
  path: z.array(z.string()),
});
export type Request = z.infer<typeof Request>;

/** Its JSON. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** The request out of its JSON. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
