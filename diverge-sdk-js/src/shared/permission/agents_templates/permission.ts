// One grant's worth over agent templates.

import { z } from "zod";
import { Tagging } from "../tagging.js";
import { within } from "../within.js";
import { Make } from "./make.js";
import { Over } from "./over.js";
import { Within } from "./within.js";

/**
 * What one grant over agent templates allows, in one of three shapes told apart
 * on the wire by their very form: a bare array of `Make` actions; an object of `Over`
 * actions and how far they reach; or an object of tagging
 * actions, how far they reach, and which tags. An object that is
 * none of these — an action of one shape among another's, a member
 * missing, a `within` that is not `"any"`, `"attached"`,
 * `{"ids":[…]}` or a `Tags` — does not decode. The shapes are tried
 * in this order, as serde tries them.
 */
export const Permission = z.union([
  /** To make: the `Make` actions held, as a bare array. Nothing is judged but that the action is held. */
  z.array(Make),
  /** Over agent templates that exist: the `Over` actions held, reaching every one of them, the templates of the agents that have the asking tool, the ones listed, or only those the `Tags` let through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, `"attached"`, the agent templates listed, or the tags as a test. */
    within: Within,
  }),
  /** Tagging agent templates: putting tags on, taking them off, or both, reaching as far as an `Over` grant may, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, `"attached"`, the agent templates listed, or the tags as a test. */
    within: Within,
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
