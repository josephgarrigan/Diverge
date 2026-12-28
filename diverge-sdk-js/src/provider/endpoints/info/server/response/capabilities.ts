// What a provider does, of everything the specification lets a
// provider do.

import { z } from "zod";
import { ContainersCapabilities } from "./containers_capabilities.js";
import { ImagesCapabilities } from "./images_capabilities.js";

/**
 * Which of the specification's optional parts this provider serves. Every
 * provider serves every endpoint's wire, but not every provider does everything
 * a request may ask: one runs no containers, one has no Store, one pulls from
 * no registry, one exposes nothing. Each such part is one member here, and a
 * request past it is not a failure but a refusal the endpoint has a variant of
 * its own for. Flat, and tolerant: a member absent is the capability absent; a
 * member a reader does not know is ignored.
 */
export const Capabilities = z.looseObject({
  /**
   * The provider runs containers, and for which platforms: an object
   * of `platforms`, one or more, each `os/architecture`. A run names
   * no platform; the provider runs one of these that the image has.
   * Absent, it runs none, and each run answers `Unsupported`.
   * `memory_usage` and `disk_usage` each say whether the provider
   * answers that channel of a run with a count of bytes; absent,
   * `false`, and the channel answers `Unsupported`.
   */
  containers: ContainersCapabilities.optional(),
  /**
   * What the provider does with images. `store`: it keeps the Store for its
   * callers, their images by digest; absent, `false`: it keeps none, and every Store
   * endpoint answers `Unsupported`. `registries`: the registries it pulls
   * from, each a host; absent, none.
   */
  images: ImagesCapabilities.optional(),
  /** The provider serves, to the public, what the identities connected to it expose. Absent, `false`: it exposes nothing, and expose::url and expose::run each answer `Unsupported`. */
  expose: z.boolean().optional(),
});
export type Capabilities = z.infer<typeof Capabilities>;
