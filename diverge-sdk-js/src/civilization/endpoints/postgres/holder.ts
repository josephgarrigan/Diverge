// Who holds a connection open.

import { z } from "zod";
import { Creator } from "../../creator/creator.js";
import { Container } from "./container.js";

/**
 * Who holds a connection open: a container, whose driver opened it —
 * see `Container` — or whoever opened it with a
 * `compartments.connect`: the account, or the agent or tool the
 * request came from. Externally tagged, snake case, and flattened
 * into its `Connection`: `"container":…` or `"client":…`, exactly one
 * of them.
 */
export const Holder = z.union([
  /** A container, whose driver opened it. */
  z.strictObject({ container: Container }),
  /** Whoever opened it with a `compartments.connect`. */
  z.strictObject({ client: Creator }),
]);
export type Holder = z.infer<typeof Holder>;
