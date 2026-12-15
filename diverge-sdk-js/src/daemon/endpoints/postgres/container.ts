// The container holding a connection: an agent or a tool.

import { z } from "zod";
import { Agent } from "../../reference/agent.js";
import { Tool } from "../../reference/tool.js";

/**
 * One container, as the database knows it: an agent on record, named
 * once and for all — by template and index — since a name may be
 * absent and the daemon answers the form that always names; or a
 * tool, by the template it was made from and whose it is, the owner
 * in its once-and-for-all form, see `reference.Tool`. Another
 * daemon's tool holds no connection here, so the owner is never one.
 * On the wire one object with one member, named for the family:
 * `{"agent":{"template":…,"index":…}}` or
 * `{"tool":{"template":…,"owner":…}}`. A container reaches three
 * compartments, and holds a connection through one of them at a
 * time.
 */
export const Container = z.union([
  /** An agent, as `reference.Agent` names one. */
  z.strictObject({ agent: Agent }),
  /** A tool, as `reference.Tool` names one. */
  z.strictObject({ tool: Tool }),
]);
export type Container = z.infer<typeof Container>;
