// One tool, named by its template and whose it is.

import { z } from "zod";
import { Owner } from "./owner.js";

/**
 * One tool: its template, by id, and whose it is — the one agent,
 * nobody in particular, or another civilization — see `Owner`. The pair
 * names the tool, which the `tools` list reports one item for: a
 * template that is none, and an owner the template has no tool
 * under, are each the request's `NotFound`. One JSON object:
 * `{"template":…,"owner":…}`.
 *
 * A tool has no name of its own and no index: nothing makes one but
 * an agent's declaring or listing its template, and its template and
 * its owner are all there is to tell it by.
 */
export const Tool = z.strictObject({
  /** The tool template, by id: the hash of its canonical bytes, as the `tools` list reports it. */
  template: z.string(),
  /** Whose the tool is: see `Owner`. */
  owner: Owner,
});
export type Tool = z.infer<typeof Tool>;
