// One agent, by what names it once and for all.

import { z } from "zod";

/** An agent by its template and its index, and nothing beside: the form that is stored, compared and hashed. An object with any other member is none. */
export const Agent = z.strictObject({
  /** The template it was made from, by id. */
  template: z.string(),
  /** Its number among all agents the civilization ever made from that template. */
  index: z.number().int().nonnegative(),
});
export type Agent = z.infer<typeof Agent>;
