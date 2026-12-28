// The agent, made.

import { z } from "zod";

/**
 * The agent exists: what names it. Its template and its index name it
 * once and for all; its name, while it keeps it.
 */
export const Created = z.strictObject({
  /** The name the request gave it; absent when the request gave none. */
  name: z.string().optional(),
  /** The template it was made from, by id: the one the request named. */
  template: z.string(),
  /** Its number among every agent the civilization made from that template. */
  index: z.number().int().nonnegative(),
});
export type Created = z.infer<typeof Created>;
