// What narrows a list of agents.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Key } from "../../../../../../shared/permission/agents/key.js";
import { Creator } from "../../../../../creator/creator.js";
import { Active } from "./active.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over agents: every member optional, and every one given
 * a condition an agent passes or does not. In a list request it is
 * flattened into the request and narrows what the daemon sends; in a
 * grant it is read as a test. A filter with no member given passes
 * everything. A member that lists candidates matches any one of them;
 * an empty list is absent, and matches everything.
 */
export const Filter = z.object({
  /** Exactly these agents, each by its template and index. Absent when empty, and then any agent. */
  agents: skipEmpty(z.array(Key)),
  /** Any one of these names, as a create gave them. */
  names: skipEmpty(z.array(z.string())),
  /** Made from any one of these templates, by id. */
  templates: skipEmpty(z.array(z.string())),
  /** Made by any one of these, directly. Absent when empty, and then made by anybody. */
  creators: skipEmpty(z.array(Creator)),
  /** Whether active now — `true`, or not, `false` — or ever: `"ever"`, active at some time, or `"never"`, the agents that have never run. See `Active`. Absent, any. */
  active: Active.optional(),
  /** Whether deployed — its container up — or not; absent, either. */
  deployed: z.boolean().optional(),
  /** Having a tool of any one of these tool templates, by id: an agent whose LAST registration declared one of them, as its `dependencies` say, or whose record lists one, as its `tools` say — another daemon's tool among them. Absent when empty, and then whatever tools it has, or none. */
  tool_templates: skipEmpty(z.array(z.string())),
  /** Every one of these among the thing's tags. Absent when empty, and then any tags. */
  all_tags: skipEmpty(z.array(z.string())),
  /** Any one of these among the thing's tags; with `all_tags`, both hold. Absent when empty. */
  any_tags: skipEmpty(z.array(z.string())),
  /** The earliest `created` to list, inclusive; absent, no earliest. */
  created_from: UtcDateTime.optional(),
  /** The latest `created` to list, inclusive; absent, no latest. */
  created_to: UtcDateTime.optional(),
});
export type Filter = z.infer<typeof Filter>;
