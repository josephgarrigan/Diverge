// What the container's program declared when it registered.

import { z } from "zod";
import { Template } from "../../../../../../../shared/containers/dependencies/template.js";
import { Grant } from "../../../../../../../shared/permission/grant.js";
import { skipEmpty } from "../../../../../../../wire/encode.js";

/**
 * The program's answer to its registration, as `begun` carries it:
 * the dependencies it declared, each a tool container the caller
 * deploys, and the permissions it holds over the civilization. Both are the
 * container's for its life. The provider carries them to the caller
 * in one `registration` ask when either is non-empty, and reads
 * neither.
 */
export const Registered = z.object({
  /** The dependencies, in the order the program declared them. Absent when empty. */
  dependencies: skipEmpty(z.array(Template)),
  /** What the program may ask of the civilization, as grants, in the order it declared them. Absent when empty. */
  permissions: skipEmpty(z.array(Grant)),
});
export type Registered = z.infer<typeof Registered>;
