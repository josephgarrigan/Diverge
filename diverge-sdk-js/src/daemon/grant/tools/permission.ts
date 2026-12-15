// One grant's worth over tools.

import { z } from "zod";
import { Tagging } from "../../../shared/permission/tagging.js";
import { only, within } from "../../../shared/permission/within.js";
import { Over } from "../../../shared/permission/tools/over.js";
import { Filter } from "../../endpoints/tools/list/client/request/filter.js";

/**
 * What one grant over tools allows, in one of two shapes told apart
 * on the wire by their very form, as `grant` states them: an object
 * of `Over` actions and how far they reach; or an object of tagging
 * actions, how far they reach, and which tags. An object that is
 * neither — an action of one shape among the other's, a member
 * missing — does not decode. The shapes are tried in this order, as
 * serde tries them.
 */
export const Permission = z.union([
  /** Over tools that exist: the `Over` actions held, reaching every one of them, or only those the `Filter` lets through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, or the filter as a test. */
    within: within(only(Filter, ["tools"])),
  }),
  /** Tagging tools: putting tags on, taking them off, or both, reaching every one or only those the `Filter` lets through, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, or the filter as a test. */
    within: within(only(Filter, ["tools"])),
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
