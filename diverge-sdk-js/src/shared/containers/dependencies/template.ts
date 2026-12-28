// One tool template: what an agent's program declares as a
// dependency, and what a civilization makes a tool from.

import { z } from "zod";
import { Expose } from "../../../civilization/expose/expose.js";
import { sha256 } from "../../canonical/index.js";
import { Image, hashed as hashedImage } from "../request/image.js";
import { skipEmpty } from "../../../wire/encode.js";

/**
 * One tool container, as a template: everything the caller needs to deploy it
 * that the tool's image does not say for itself, as fields and not as words. An
 * agent's program declares one for each tool it depends on, and it is the
 * civilization's tool template — what a `tools.templates.create` makes and an
 * agent's record lists by id — one shape and one id either way. A tool
 * container depends on nothing. The image is a tool's, and its own document
 * says how the tool is kept running, how far it is shared, and the memory and
 * the disk it needs. Here: the image, what the container is given beyond what
 * the image needs, the arguments, and what of the tool is reached at a public
 * URL. The same template under the same owner is the same tool, whichever way
 * an agent has it.
 */
export const Template = z.object({
  /** The image: a digest and its references, as a `containers.tools.run` request names one. A tool's. */
  image: Image,
  /** The memory the tool container has beyond what its image says it needs, in bytes. `0` gives it what the image needs and no more. The container's limit is the image's own `memory` and this, summed: a sum past 2 to the power 64 less 1 is refused where an agent comes to have the tool — the registration's error, or the attach's. */
  extra_memory: z.number().int().nonnegative(),
  /** The bytes the tool container may write beyond what its image says it needs. `0` gives it what the image needs and no more. The container's limit is the image's own `disk` and this, summed, as `extra_memory` is. */
  extra_disk: z.number().int().nonnegative(),
  /** The arguments the tool container is registered with — the `arguments` of the run request that makes it, verbatim. */
  arguments: z.json(),
  /** What of the tool is reached at a public URL: see `civilization.expose`. Of an image of any mode and scope, though one whose scope is `instance` has no `path` named. Open for as long as the tool is there to expose. Absent when empty. */
  expose: skipEmpty(z.array(Expose)),
});
export type Template = z.infer<typeof Template>;

/**
 * The template as its id hashes it: the same, with the image's references
 * absent, and `expose` left out when it is empty, so that an empty list and an
 * absent one are one template.
 */
export function hashed(template: Template): Template {
  const { expose, ...rest } = template;
  const present = expose === undefined || expose.length === 0 ? {} : { expose };
  return { ...rest, ...present, image: hashedImage(template.image) } as Template;
}

/** The template's id: the lowercase hexadecimal SHA-256 of its canonical bytes. */
export function id(template: Template): Promise<string> {
  return sha256(hashed(template));
}
