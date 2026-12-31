// One tool, by what names it once and for all.

import { z } from "zod";
import { Owner } from "./owner.js";

/** A tool by its template and whose it is, and nothing beside. An object with any other member is none. */
export const Tool = z.strictObject({
  /** The tool template it was made from, by id. */
  template: z.string(),
  /** Whose it is. */
  owner: Owner,
});
export type Tool = z.infer<typeof Tool>;
