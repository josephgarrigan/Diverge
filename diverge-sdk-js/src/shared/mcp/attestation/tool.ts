// The tool on the other side.

import { z } from "zod";
import { Image } from "../../../civilization/endpoints/agents/create/client/request/image.js";
import { Owner } from "../../../civilization/key/owner.js";

/**
 * A tool, as the civilization attests it on the `_meta` of what its
 * server answers: the result of a tool call and of a resource read,
 * each tool of a tools list, each resource of a resources list, each
 * notification. One object, its `kind` the string `tool`:
 * `{"kind":"tool","image":…,"template":…,"owner":…}`.
 *
 * A tool is its template and its owner, and the image its container
 * was made from: the image and the template are the run request's,
 * and the owner the agent the tool is for, or nobody in particular:
 * see `key.Owner`.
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
