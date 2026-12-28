// Whose a tool is: one agent's, or nobody's.

import { z } from "zod";
import { Agent } from "./agent.js";

/**
 * Whose a tool is, as the civilization answers it: the one agent it is for,
 * once and for all, where its image's `scope` is `instance`; or nobody
 * in particular, where it is `template`. Externally tagged on the wire,
 * snake case: `{"agent":{"template":…,"index":…}}` or the string
 * `"template"`.
 */
export const Owner = z.union([
  /** The one agent, once and for all: a tool's whose template's image's `scope` is `instance`. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular: a tool's whose template's image's `scope` is `template`. */
  z.literal("template"),
]);
export type Owner = z.infer<typeof Owner>;
