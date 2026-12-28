// The member an agent's create names beside its name.

import { z } from "zod";

/**
 * What a create names beside the name: the template. Flattened into
 * an agent's create, so its member is the request's own.
 */
export const Inner = z.object({
  /** The template the container is made from, by its id. */
  template: z.string(),
});
export type Inner = z.infer<typeof Inner>;
