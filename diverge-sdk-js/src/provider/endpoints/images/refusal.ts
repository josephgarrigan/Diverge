// The refusal the handlers answer on their own, without asking the
// manager: a digest the caller owns no image by.

import type { Error } from "../../../shared/error.js";

/**
 * The error for a digest the caller owns no image by: the manager
 * answered none.
 *
 * ```json
 * {"kind":"image","error":"no image `sha256:…` in the Store"}
 * ```
 */
export function unknown(digest: string): Error {
  return { kind: "image", error: `no image \`${digest}\` in the Store` };
}
