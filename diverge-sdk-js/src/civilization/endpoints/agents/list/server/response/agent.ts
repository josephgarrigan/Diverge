// One agent, as the civilization lists it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../../civilization/creator/creator.js";
import { Listing } from "./listing.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { Grant } from "../../../../../../shared/permission/grant.js";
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
  /** The `logs_index` of its latest log item: how long its log is, and where a read that wants only what comes next starts. `0` for an empty log. */
  logs_index: z.number().int().nonnegative(),
  /** The tools its record lists, each keyed by the id of its tool template, its value `{}`: what an `attach` gave it and no `detach` took. See `Listing`. Absent when empty. The `tools` list reports the same from the other side. */
  tools: skipEmpty(z.record(z.string(), Listing)),
  /** The tool templates its LAST registration declared, by id, in the order it first declared them, each once: the tools it has as dependencies now, as `tools` lists them from the other side. A registration replaces them whole. A template here may be among `tools` as well: the agent has that tool once. Absent when empty — an agent that never registered, or declared nothing. */
  dependencies: skipEmpty(z.array(z.string())),
  /** What its container declared it may ask of the civilization, at its registration when it last started. Declared anew at every start, so it changes as the image does. Absent when empty — an agent whose container declared none, or has never started. */
  permissions: skipEmpty(z.array(Grant)),
  /** Its tags, sorted bytewise: what `tag` put on it and `untag` has not taken off. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
});
export type Agent = z.infer<typeof Agent>;

/**
 * Keyed by the template and the index, which together name the agent
 * once and for all; the name is not in it.
 */
export const key: Keyed<Agent> = (agent) => ({ template: agent.template, index: agent.index });
