// One agent, as the civilization lists it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../../civilization/creator/creator.js";
import { Listing } from "./listing.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { Provider } from "../../../../../agent_log/provider.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * One agent of the caller's: what the civilization knows of it without
 * reading its log.
 *
 * Everything here the civilization holds for the agent's life, so a list
 * costs no more than the agents it names. What an agent has SAID is its
 * `logs`, read separately; what it was made from is its template's,
 * named by id, and is not repeated here.
 */
export const Agent = z.object({
  /** The name, as its create gave it, if it gave one; absent for an agent made with none, which is reached by its template and its index alone. */
  name: z.string().optional(),
  /** The template it was made from, by id: the hash a `templates.create` answered, and what a `templates.list` names it by. */
  template: z.string(),
  /** Its number among all agents the civilization ever made from that template, deleted ones included: the first made is `1`, each after is one more, and no number is given twice. The template and the index together name the agent once and for all, where a name is free again once the agent is deleted. */
  index: z.number().int().nonnegative(),
  /** Who made it: the client, over an endpoint, or the agent or the tool of the client's that did so through the civilization. One `Creator`, the direct maker; the maker's own maker is on the maker's list item. */
  creator: Creator,
  /** When the create made it. */
  created: UtcDateTime,
  /** Whether the agent is active now: working, a loop running in it. Whether its container is up is `deployed`. */
  active: z.boolean(),
  /** When that last changed: the time its loop began, if one runs; the time its last loop ended, if not; absent for an agent that has never run a loop. */
  last_active: UtcDateTime.optional(),
  /** Whether its container is up now. */
  deployed: z.boolean(),
  /** When that last changed; absent for one never deployed. */
  last_deployed: UtcDateTime.optional(),
  /** The provider it is deployed on, or was last; absent for an agent never deployed. See `Provider`. */
  provider: Provider.optional(),
  /** The `logs_index` of its latest log item, deleted since or not: a read that wants only what comes next starts one past it. `0` for an agent whose log never held one. */
  logs_index: z.number().int().nonnegative(),
  /** The tools attached to it, each keyed by the id of its tool template, its value `{}`: what an `attach` gave it and no `detach` took. See `Listing`. The tools of its template are not here: that lists them. Absent when empty. The `tools` list reports every tool the agent has, either way, from the other side. */
  tools: skipEmpty(z.record(z.string(), Listing)),
  /** Its tags, sorted bytewise: what `tag` put on it and `untag` has not taken off. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
});
export type Agent = z.infer<typeof Agent>;

/**
 * Keyed by the template and the index, which together name the agent
 * once and for all; the name is not in it.
 */
export const key: Keyed<Agent> = (agent) => ({ template: agent.template, index: agent.index });
