// Whose a tool is: one agent's, nobody's, or another daemon's.

import { z } from "zod";
import { Agent } from "./agent.js";
import { Remote } from "./remote.js";

/**
 * Whose a tool is. A tool of this daemon is whose its image's `scope`
 * says: the one agent it is for, where the `scope` is `instance`, or
 * nobody in particular, where it is `template`, every agent that has
 * it being served the one. A tool another daemon runs is that
 * daemon's: see `Remote`. The agent is named either way, by name or
 * once and for all: see `Agent`. Externally tagged on the wire,
 * snake case: `{"agent":{"name":…}}` or
 * `{"agent":{"template":…,"index":…}}`, the string `"template"`, or
 * `{"daemon":{"daemon":…}}`. The daemon answers the once-and-for-all
 * form, as `key.Owner`.
 */
export const Owner = z.union([
  /** The one agent: a tool's whose template's image's `scope` is `instance`. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular: a tool's whose template's image's `scope` is `template`, of which the template has at most one. */
  z.literal("template"),
  /** Another daemon: a tool that daemon runs, reached over its `connect`. */
  z.strictObject({ daemon: Remote }),
]);
export type Owner = z.infer<typeof Owner>;
