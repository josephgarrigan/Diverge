// The actions that give an agent a tool, and take one from it.

import { z } from "zod";

/**
 * What a grant allows over a tool template and an agent together:
 * changing which tools the agent's record lists. Snake case on the
 * wire: `"attach"`, `"detach"`.
 *
 * Each names no endpoint of its own: it is an `agents.edit` that adds
 * a template to the agent's `tools`, or takes one out.
 *
 * - `attach`: List the template on the agent: the agent has the tool made from it.
 * - `detach`: Take the template off the agent's list.
 */
export const Attach = z.enum(["attach", "detach"]);
export type Attach = z.infer<typeof Attach>;
