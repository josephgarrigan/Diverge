// What a provider does with images.

import { z } from "zod";
import { skipEmpty } from "../../../../../wire/encode.js";

/**
 * What the provider does with images: whether it keeps the Store, and
 * the registries it pulls from. A provider that does nothing with images sends no object, or an empty one.
 */
export const ImagesCapabilities = z.looseObject({
  /**
   * The provider keeps the Store for its callers. `true`, it answers
   * `images.list`, `push`, `merge`, `publish` and `delete`, and
   * `images.read` looks in it first. `false`, each of the five answers
   * `Unsupported`, and `read` answers `Unsupported` when `registries` is
   * empty as well. Absent, `false`.
   */
  store: z.boolean().optional(),
  /** The registries the provider pulls from, each a host. Absent, none. */
  registries: skipEmpty(z.array(z.string())),
});
export type ImagesCapabilities = z.infer<typeof ImagesCapabilities>;
