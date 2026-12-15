// One tool, once and for all.

import { z } from "zod";
import { Owner } from "./owner.js";

/**
 * One tool, once and for all: the template it was made from, by id,
 * and whose it is — the agent, itself once and for all, for a tool
 * whose image's `scope` is `instance`; nobody in particular for one
 * whose `scope` is `template`; another daemon for a tool that daemon
 * runs. One JSON object: `{"template":…,"owner":…}`. See
 * `reference.Tool`, the form a request names one by.
 */
export const Tool = z.object({
  /** The tool template it was made from, by id — the hash of the template's canonical bytes. */
  template: z.string(),
  /** Whose it is: see `Owner`. */
  owner: Owner,
});
export type Tool = z.infer<typeof Tool>;
