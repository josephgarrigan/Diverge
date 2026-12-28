// What `POST /register` answers with: the dependencies the program
// wants beside it, each one a tool container the caller deploys, and
// the permissions it holds over the civilization.

import { z } from "zod";
import { Template } from "../../../../shared/containers/dependencies/template.js";
import { Grant } from "../../../../shared/permission/grant.js";
import { skipEmpty } from "../../../../wire/encode.js";

/**
 * The body of a `2xx` to `POST /register`.
 *
 * Fixed for the container's life, as the arguments are: registration
 * happens once, and this is what the program says it needs, once. An
 * empty answer — `{}` is one — is a program that needs nothing and
 * asks the civilization for nothing. The proxy carries the members to the
 * provider on its `begun`, and the provider asks the caller to deploy
 * each dependency and to hold the program to its permissions; see
 * `Template` for what a dependency is, and for what the image can say
 * of one and what it cannot, and `Grant` for a permission.
 */
export const Response = z.object({
  /** The dependencies, in the order the program names them. A tool container's are ignored. Absent, none. */
  dependencies: skipEmpty(z.array(Template)),
  /**
   * What the program may ask of the civilization, as grants: the whole of its
   * authority for this run, held to nothing else, and declared again
   * at every start. Either kind of container's. Absent, none:
   * everything the program asks that a grant judges is refused. No
   * grant judges the civilization's `info`: it is served whatever is
   * declared.
   */
  permissions: skipEmpty(z.array(Grant)),
});
export type Response = z.infer<typeof Response>;
