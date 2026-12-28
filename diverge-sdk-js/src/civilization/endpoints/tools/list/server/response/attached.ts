// One agent that has a tool.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Agent } from "../../../../../../civilization/key/agent.js";

/**
 * One agent that has the tool, and how: its last registration
 * declared the tool's template, its record lists it, or both. A tool
 * an agent owns has at most one, its owner; a tool that is nobody's
 * in particular every agent that has it.
 */
export const Attached = z.object({
  /** The agent, by its `key`: its template and its index, with its name beside when it has one. */
  agent: Agent,
  /** When the agent's registration last declared the template. On the wire an RFC 3339 timestamp in UTC. Every registration that declares it moves this forward; one that leaves it out takes it away. Absent where the agent's program does not declare the tool. */
  declared: UtcDateTime.optional(),
  /** Whether the agent's record lists the template, in its `tools`. An agent here has the tool one way at least: declared, listed, or both. */
  listed: z.boolean(),
});
export type Attached = z.infer<typeof Attached>;
