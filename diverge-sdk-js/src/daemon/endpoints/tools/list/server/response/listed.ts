// One tool, as the daemon holds it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Exposure } from "../../../../../../daemon/expose/exposure.js";
import { Creator } from "../../../../../../daemon/creator/creator.js";
import { Owner } from "../../../../../../daemon/key/owner.js";
import { Mode } from "../../../../../../shared/containers/info/mode.js";
import { Scope } from "../../../../../../shared/containers/info/scope.js";
import type { Key, Keyed } from "../../../../../../shared/listing/keyed.js";
import { Grant } from "../../../../../../shared/permission/grant.js";
import { Shown } from "../../../templates/shown.js";
import { Attached } from "./attached.js";
import { Run } from "./run.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * One tool: its template and its owner, which together name it, when
 * it was made, who made it, its tags, the template, with its
 * arguments where the request asked for them, the agents that have
 * it, and its run, if its container is up. The tags are the tool's
 * and not the template's: not in it, and not in its hash.
 *
 * # Another daemon's tool
 *
 * A tool an agent's record lists from another daemon is listed here
 * as well, its owner that daemon. This daemon knows what its agents'
 * records say of it and what it routed into it, and nothing of what
 * it is made from: its `mode`, its `template`, its `run`, its
 * `permissions` and its `exposures` are absent, and it carries no
 * tags. Its `scope` is what the listing says: `instance` where the
 * listing names the agent that owns the tool there, `template` where
 * it names none. It is `deployed` while this daemon's connect to
 * it is open.
 */
export const Listed = z.object({
  /** The template, by id: the lowercase hexadecimal SHA-256 of its canonical bytes, as `tools` states it. */
  id: z.string(),
  /** Whose the tool is: the one agent, or nobody in particular, as its image's scope decides; or another daemon. See `key.Owner`. */
  owner: Owner,
  /** How the tool is kept running, as its image's `mode` says: lazy, run while anything holds it, or eager, held as well by any agent that has it. See `Mode`. Absent for another daemon's tool. */
  mode: Mode.optional(),
  /** How far the tool is shared, as its image's `scope` says: one per agent, or one for all. See `Scope`. Another daemon's tool has the scope its listing says: `instance` where the listing names its owning agent there, `template` where it names none. */
  scope: Scope.optional(),
  /** When the tool was made: by the first registration that declared the template under this owner, or the first edit that listed it. On the wire an RFC 3339 timestamp in UTC. */
  created: UtcDateTime,
  /** Who made it: the agent whose registration first declared the template under this owner, or whoever's edit first listed it. One `Creator`, the direct maker; the maker's own maker is on the maker's list item. */
  creator: Creator,
  /** Its tags, sorted bytewise: what `tag` put on it and `untag` has not taken off. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
  /** The template: every member of it, as it was made, and its `arguments` only where the request said `"arguments": true`. See `Shown`. With the arguments it is the bytes the id is the hash of; without them it is not. Absent for another daemon's tool. */
  template: Shown.optional(),
  /** The agents that have it now — every agent whose LAST registration declared the template under this owner, and every agent whose record lists it, in the order they first had it, each with how: see `Attached`. At most one for a tool an agent owns. Absent when empty: a tool nothing but a connect keeps. */
  agents: skipEmpty(z.array(Attached)),
  /** Whether it is active now: working, a call or a read the daemon routed into it in flight — what its log marks `active`. */
  active: z.boolean(),
  /** When that last changed: the time its first call or read in flight began, if one is; the time its last ended, if not; absent for a tool never asked. */
  last_active: UtcDateTime.optional(),
  /** Whether its container is up now. */
  deployed: z.boolean(),
  /** When that last changed: the time its container came up, if it is up; the time it last went down, if not; absent for one never deployed. */
  last_deployed: UtcDateTime.optional(),
  /** Its run, while it is deployed: see `Run`. Absent while it does not run, and for another daemon's tool, which runs there. */
  run: Run.optional(),
  /** What its container declared it may ask of the daemon, at its registration when it last started: see `Grant`. Declared anew at every start, so it changes as the image does. Absent when empty — a tool whose container declared none, or has never started. */
  permissions: skipEmpty(z.array(Grant)),
  /** What of it is reached at a public URL, as each of its template's exposures came to. See `Exposure`. Absent when empty. */
  exposures: skipEmpty(z.array(Exposure)),
});
export type Listed = z.infer<typeof Listed>;

/**
 * Keyed by the template's id and the owner, which together name the
 * tool — the owner less an agent's name, which is carried beside it
 * and is not what names the agent.
 */
export const key: Keyed<Listed> = (listed) => ({ id: listed.id, owner: ownerKey(listed.owner) });

/**
 * The owner as a key: the agent by template and index, `template`, or
 * the other daemon with the way beyond it and the agent there, an
 * absent route written as the empty one it is and an absent agent as
 * `null`.
 */
function ownerKey(owner: Owner): Key {
  if (owner === "template") {
    return owner;
  }
  if ("agent" in owner) {
    return { agent: { template: owner.agent.template, index: owner.agent.index } };
  }
  const { daemon, route, agent } = owner.daemon;
  return { daemon: { daemon, route: route ?? [], agent: agent ?? null } };
}
