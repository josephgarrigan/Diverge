// One grant's worth over tools.

import { z } from "zod";
import { Tagging } from "../tagging.js";
import { within } from "../within.js";
import { Over } from "./over.js";
import { Within } from "./within.js";

/**
 * What one grant over tools allows, in one of two shapes told apart
 * on the wire by their very form, as `permission` states them: an
 * object of `Over` actions and how far they reach; or an object of
 * tagging actions, how far they reach, and which tags. There is no
 * making shape: nothing on the wire makes a tool. An object that is
 * neither — an action of one shape among the other's, a member
 * missing, a `within` that is not `"any"`, `"attached"`, `"self"`,
 * `{"tools":[…]}` or a `Tags` — does not decode. The shapes are tried
 * in this order, as serde tries them.
 */
export const Permission = z.union([
  /** Over tools that exist: the `Over` actions held, reaching every one of them, the ones the agent has, the tool itself, the ones listed, or only those the `Tags` let through, read as a test. */
  z.strictObject({
    /** The actions. */
    actions: z.array(Over),
    /** How far: `"any"`, `"attached"`, `"self"`, the tools listed, or the tags as a test. See `Within`. */
    within: Within,
  }),
  /** Tagging tools: putting tags on, taking them off, or both, reaching as far as an `Over` grant may, and touching any tag or only the ones listed. */
  z.strictObject({
    /** `tag`, `untag`, or both. */
    actions: z.array(Tagging),
    /** How far: `"any"`, `"attached"`, `"self"`, the tools listed, or the tags as a test. See `Within`: the reach of a tagging grant is the reach of any grant over tools, word for word. */
    within: Within,
    /** Which tags: `"any"`, or only these. */
    tags: within(z.array(z.string())),
  }),
]);
export type Permission = z.infer<typeof Permission>;
