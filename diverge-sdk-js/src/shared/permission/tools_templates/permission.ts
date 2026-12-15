// One grant's worth over tool templates.

import { z } from "zod";
import { Within as AgentsWithin } from "../agents/within.js";
import { Tagging } from "../tagging.js";
import { within } from "../within.js";
import { Attach } from "./attach.js";
import { Make } from "./make.js";
import { Over } from "./over.js";
import { Within } from "./within.js";

/**
 * What one grant over tool templates allows, in one of four shapes
 * told apart on the wire by their very form, as `permission` states
 * them: a bare array of `Make` actions; an object of `Over` actions
 * and how far they reach; an object of `Attach` actions, the
 * templates they reach and the agents they reach; or an object of
 * tagging actions, how far they reach, and which tags. An object
 * that is none of these — an action of one shape among another's, a
 * member missing, a `within` that is not `"any"`, `"attached"`,
 * `{"ids":[…]}` or a `Tags` — does not decode. The shapes are tried
 * in this order, as serde tries them.
 */
export const Permission = z.union([
  /** To make: the `Make` actions held, as a bare array. Nothing is judged but that the action is held. */
  z.array(Make),
  /** Over tool templates that exist: the `Over` actions held, reaching every one of them, the templates of the tools the agent has, the ones listed, or only those the `Tags` let through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, `"attached"`, the tool templates listed, or the tags as a test. */
    within: Within,
  }),
  /**
   * Giving agents tools, and taking them: the `Attach` actions held,
   * the templates they reach and the agents they reach,
   * `{"actions":["attach"],"within":…,"agents":…}`. The rules:
   *
   * 1. **One grant carries both reaches.** It allows an edit of an
   *    agent's `tools` only where it reaches both the template added
   *    or taken and the agent. Two grants, one reaching the template
   *    and another the agent, allow nothing together.
   * 2. **It is the whole of what such an edit takes.** No `edit` over
   *    the agent is asked beside it, and no other grant over the
   *    template.
   * 3. **Another daemon's tool has no template here.** It is reached
   *    where `within` is `"any"` or lists its template's id, never by
   *    a tag.
   */
  z.strictObject({
    /** `attach`, `detach`, or both. */
    actions: z.array(Attach),
    /** The templates: `"any"`, `"attached"`, the tool templates listed, or the tags as a test. */
    within: Within,
    /** The agents: see `agents.Within`. */
    agents: AgentsWithin,
  }),
  /** Tagging tool templates: putting tags on, taking them off, or both, reaching as far as an `Over` grant may, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, `"attached"`, the tool templates listed, or the tags as a test. */
    within: Within,
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
