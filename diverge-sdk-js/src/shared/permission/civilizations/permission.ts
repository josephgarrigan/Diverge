// One grant's worth over remote civilizations.

import { z } from "zod";
import { reach } from "../reach.js";
import { Tagging } from "../tagging.js";
import { within } from "../within.js";
import { Make } from "./make.js";
import { Over } from "./over.js";
import { Listed } from "./listed.js";

/**
 * What one grant over remote civilizations allows, in one of three shapes told apart
 * on the wire by their very form: a bare array of `Make` actions; an object of `Over`
 * actions and how far they reach, by tags; or an object of tagging
 * actions, how far they reach, and which tags. An object that is
 * none of these — an action of one shape among another's, a member
 * missing — does not decode. The shapes are tried in this order, as
 * serde tries them.
 */
export const Permission = z.union([
  /** To make: the `Make` actions held, as a bare array. Nothing is judged but that the action is held. */
  z.array(Make),
  /** Over remote civilizations' records: the `Over` actions held, reaching every one, or only those the tags let through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, the remote civilizations listed, or the tags as a test. */
    within: reach(Listed),
  }),
  /** Tagging remote civilizations' records: putting tags on, taking them off, or both, reaching every one or only those the tags let through, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, the remote civilizations listed, or the tags as a test. */
    within: reach(Listed),
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
