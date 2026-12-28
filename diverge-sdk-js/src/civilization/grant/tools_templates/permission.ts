// One grant's worth over tool templates.

import { z } from "zod";
import { Tagging } from "../../../shared/permission/tagging.js";
import { only, within } from "../../../shared/permission/within.js";
import { Attach } from "../../../shared/permission/tools_templates/attach.js";
import { Make } from "../../../shared/permission/tools_templates/make.js";
import { Over } from "../../../shared/permission/tools_templates/over.js";
import { Filter as AgentsFilter } from "../../endpoints/agents/list/client/request/filter.js";
import { Filter } from "../../endpoints/tools/templates/list/client/request/filter.js";

/**
 * What one grant over tool templates allows, in one of four shapes
 * told apart on the wire by their very form, as `grant` states them:
 * a bare array of `Make` actions; an object of `Over` actions and how
 * far they reach; an object of `Attach` actions, the templates they
 * reach and the agents they reach; or an object of tagging actions,
 * how far they reach, and which tags. An object that is none of
 * these — an action of one shape among another's, a member missing —
 * does not decode. The shapes are tried in this order, as serde tries
 * them.
 */
export const Permission = z.union([
  /** To make: the `Make` actions held, as a bare array. Nothing is judged but that the action is held. */
  z.array(Make),
  /** Over tool templates that exist: the `Over` actions held, reaching every one of them, or only those the `Filter` lets through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, or the filter as a test. */
    within: within(only(Filter, ["ids"])),
  }),
  /**
   * Giving agents tools, and taking them: the `Attach` actions held,
   * the templates they reach and the agents they reach —
   * `{"actions":["attach","detach"],"within":…,"agents":…}`. What an
   * `agents.attach` and an `agents.detach` are judged by. The rules:
   *
   * 1. **One grant carries both reaches.** A tool is added to an
   *    agent, or taken from it, only where one grant holds the action
   *    and reaches both the tool's template and the agent. Grants
   *    only add, but never across this pair: one grant reaching the
   *    template and another reaching the agent allow nothing
   *    together.
   * 2. **It is the whole of what either takes.** No grant over the
   *    agent is asked beside it, and no other grant over the
   *    template.
   */
  z.strictObject({
    /** `attach`, `detach`, or both. */
    actions: z.array(Attach),
    /** The templates: `"any"`, or the filter as a test. */
    within: within(only(Filter, ["ids"])),
    /** The agents: `"any"`, or the agents' list filter as a test. */
    agents: within(only(AgentsFilter, ["agents", "names"])),
  }),
  /** Tagging tool templates: putting tags on, taking them off, or both, reaching every one or only those the `Filter` lets through, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, or the filter as a test. */
    within: within(only(Filter, ["ids"])),
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
