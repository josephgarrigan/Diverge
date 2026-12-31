// One file to read.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";

/**
 * Read one file out of the container. No offset and no length: a read
 * starts at the beginning and runs to whatever end it finds, because a
 * file being written to has no stable size to address into.
 */
export const Request = z.object({
  /**
   * The file, as path components from the container's root: the same
   * frame of reference a filetree stream uses, so a caller watching a
   * container reads a file by handing back the path the watch named.
   */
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
