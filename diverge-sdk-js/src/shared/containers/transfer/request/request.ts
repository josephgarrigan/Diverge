// What to move, and where.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";

/**
 * Copy one file out of this container into another. Opened on the
 * scope of the container the file is IN; the other is named by its id,
 * and the client must be running it. No `write_id`: nothing is asked of
 * the client. The file is copied whole, and the destination replaced
 * whole.
 */
export const Request = z.object({
  /** The file, as path components from this container's root. */
  path: z.array(z.string()),
  /** The container the file is written into, by the id its run answered. */
  id: z.string(),
  /** The destination, as path components from THAT container's root, replaced whole. */
  destination: z.array(z.string()),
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
