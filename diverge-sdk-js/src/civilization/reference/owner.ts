// Whose a tool is: one agent's, or nobody's.

import { z } from "zod";
import { Agent } from "./agent.js";

/**
 * Whose a tool is: whose its image's `scope` says. The one agent it is
 * for, where the `scope` is `instance`, or nobody in particular, where
 * it is `template`, every agent that has it being served the one. The
 * agent is named either way, by name or once and for all: see `Agent`.
 * Externally tagged on the wire, snake case: `{"agent":{"name":…}}` or
 * `{"agent":{"template":…,"index":…}}`, or the string `"template"`. The
 * civilization answers the once-and-for-all form, as `key.Owner`.
 */
export const Owner = z.union([
  /** The one agent: a tool's whose template's image's `scope` is `instance`. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular: a tool's whose template's image's `scope` is `template`, of which the template has at most one. */
  z.literal("template"),
]);
export type Owner = z.infer<typeof Owner>;
