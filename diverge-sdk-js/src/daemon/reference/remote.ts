// Where another daemon's tool is.

import { z } from "zod";
import { DaemonId } from "../endpoints/daemons/id.js";
import { skipEmpty } from "../../wire/encode.js";
import { Agent } from "./agent.js";

/**
 * Where a tool another daemon runs is: the daemon, the way beyond it,
 * and whose the tool is there. One JSON object:
 * `{"daemon":…}`, `{"daemon":…,"route":[…]}`,
 * `{"daemon":…,"agent":{…}}`. With the tool's template, by id, it
 * names the tool: a template's id is the hash of what the template
 * says, so it is the same on every daemon.
 *
 * The rules:
 *
 * 1. **The daemon is a record of this daemon's**, by ID: the first
 *    daemon the connect is put to.
 * 2. **The route is beyond it.** Each ID is a record of the daemon
 *    before it, and the connect is relayed along them, in order, as
 *    any request's `relay` is. Absent when empty: the tool is the
 *    first daemon's own.
 * 3. **The agent is the tool's owner there**, as the daemon that runs
 *    the tool names it, by name or by template and index. Absent, the
 *    tool is nobody's in particular there: one whose image's `scope`
 *    is `template`.
 */
export const Remote = z.strictObject({
  /** The daemon, by the ID of this daemon's record of it. */
  daemon: DaemonId,
  /** The daemons beyond it, in the order the connect is relayed along them. Absent when empty. */
  route: skipEmpty(z.array(DaemonId)),
  /** The agent the tool is for on the daemon that runs it. Absent for a tool that is nobody's in particular there. */
  agent: Agent.optional(),
});
export type Remote = z.infer<typeof Remote>;
