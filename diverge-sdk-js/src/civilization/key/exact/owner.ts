// Whose a tool is, by what names it once and for all.

import { z } from "zod";
import { Agent } from "./agent.js";

/** Whose a tool is: one agent's, `{"agent":{"template":…,"index":…}}`, or nobody's in particular, the string `"template"`. */
export const Owner = z.union([
  /** The one agent, once and for all. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular. */
  z.literal("template"),
]);
export type Owner = z.infer<typeof Owner>;
