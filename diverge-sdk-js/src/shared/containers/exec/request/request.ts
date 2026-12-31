// One command to run in a container.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json, skipEmpty } from "../../../../wire/encode.js";

/**
 * Run one command in the container: an argv run as it is, no shell
 * between — the first item a path, or a name the container's `PATH`
 * finds — its stdin the null device. A caller that wants a shell
 * names it, `["sh", "-c", "…"]`.
 */
export const Request = z.object({
  /** The command and its arguments. At least one item. */
  argv: z.array(z.string()).min(1),
  /** Where it runs, as path components from the container's root; absent, the image's `WORKDIR`. */
  cwd: z.array(z.string()).optional(),
  /** Variables set for it, over the container's own environment; absent, none. */
  env: skipEmpty(z.record(z.string(), z.string())),
});
export type Request = z.infer<typeof Request>;

/** Its JSON, and nothing in front of it. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** The request out of its JSON. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
