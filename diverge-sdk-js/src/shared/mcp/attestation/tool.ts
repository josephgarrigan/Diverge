// The tool on the other side.

import { z } from "zod";
import { Image } from "../../../daemon/endpoints/agents/create/client/request/image.js";
import { Owner } from "../../../daemon/key/owner.js";

/**
 * A tool, as the daemon attests it on the `_meta` of everything its
 * server answers: the result of each of the four exchanges, each
 * tool of a tools list, each resource of a resources list, each
 * notification. One object, its `kind` the string `tool`:
 * `{"kind":"tool","image":…,"template":…,"owner":…}`.
 *
 * A tool is its template and its owner, and the image its container
 * was made from. The rules:
 *
 * 1. **A tool this daemon runs**: the image and the template are the
 *    run request's, and the owner the agent the tool is for, or
 *    nobody in particular: see `key.Owner`.
 * 2. **A tool another daemon runs**, which an agent here lists: the
 *    owner is that daemon, as the agent's record names it, and the
 *    image and the template are what that daemon told in the
 *    `Connected` answer that opened the `tools.connect`, once, as the
 *    scope opened — this daemon's stamp, not that daemon's, which is
 *    replaced.
 */
export const Tool = z.object({
  kind: z.literal("tool"),
  /** The image it was made from. */
  image: Image,
  /** The tool template it was made from, by id. */
  template: z.string(),
  /** Whose it is: see `key.Owner`. */
  owner: Owner,
});
export type Tool = z.infer<typeof Tool>;
