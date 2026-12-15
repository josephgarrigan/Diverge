// Whose a tool is: one agent's, nobody's, or another daemon's.

import { z } from "zod";
import { Remote } from "../reference/remote.js";
import { Agent } from "./agent.js";

/**
 * Whose a tool is, as the daemon answers it: the one agent it is for,
 * once and for all, where its image's `scope` is `instance`; nobody
 * in particular, where it is `template`; or another daemon, for a
 * tool that daemon runs — as the request that listed it named it,
 * since what names an agent on another daemon is that daemon's to
 * say. Externally tagged on the wire, snake case:
 * `{"agent":{"template":…,"index":…}}`, the string `"template"`, or
 * `{"daemon":{"daemon":…}}`.
 */
export const Owner = z.union([
  /** The one agent, once and for all: a tool's whose template's image's `scope` is `instance`. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular: a tool's whose template's image's `scope` is `template`. */
  z.literal("template"),
  /** Another daemon: see `Remote`. */
  z.strictObject({ daemon: Remote }),
]);
export type Owner = z.infer<typeof Owner>;
