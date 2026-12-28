// Every tool, the tools the agent that asks has, the tool itself,
// the tools listed, or only these.

import { z } from "zod";
import { Tags } from "../tags.js";
import { Listed } from "./listed.js";

/**
 * How far a grant over tools reaches: every one there is, the tools
 * the agent holding the grant has, the one tool that holds the
 * grant, the tools listed, or only those the `Tags` let through.
 * Flat on the wire: the string `"any"`, the string `"attached"`, the
 * string `"self"`, the object `{"tools":[…]}`, or the tags object as
 * it is. No word is an object, and neither object decodes as the
 * other, so the five shapes never collide; a string that is none of
 * the words does not decode.
 *
 * # `self` is the tool that holds the grant
 *
 * The word names nothing and reaches exactly one record: the tool
 * whose container declared the grant. Held by a tool's container, it
 * reaches that tool and no other, whatever its tags or the agents
 * that have it, judged at every request. Held by an agent's
 * container it reaches nothing: an agent is no tool. It is not
 * `attached`, which reaches the other side and never the container
 * that holds the grant. It is a reach as any is, of an `Over` grant
 * and of a tagging grant alike. See `agents.Within` for the same
 * word of an agent.
 *
 * # `attached` is the tools the agent has
 *
 * The word names nothing and reaches the tools on the other side
 * from the container that holds the grant, judged at every request,
 * whether or not any of them runs. The rules:
 *
 * 1. **Held by an agent's container**, it reaches the tools the agent
 *    has: those whose templates its latest registration declared and
 *    those its record lists — the tools of its own, the shared ones,
 *    and another civilization's among them.
 * 2. **Held by a tool's container**, it reaches nothing: agents have
 *    tools, and no tool has a tool.
 *
 * See `agents.Within` for the same word the other way.
 *
 * # `{"tools":[…]}` is exactly the tools listed
 *
 * Each a `Key`, as the kind's `Listed` states: it reaches those and
 * no other, whatever their tags or the agents that have them, judged
 * at every request; one that does not exist, or no longer does, is
 * reached by nothing. An empty list reaches nothing.
 *
 * The shapes are tried in order: a word, then the list, then the
 * tags. The list requires its one member and the tags refuse it, so
 * an object is one or the other and never both.
 */
export const Within = z.union([
  /** Every one: the string `"any"`. */
  z.literal("any"),
  /** The tools the agent has: the string `"attached"`. */
  z.literal("attached"),
  /** The tool that holds the grant: the string `"self"`. */
  z.literal("self"),
  /** Exactly the tools listed: the object `{"tools":[…]}`. */
  Listed,
  /** Only the tools the tags let through, as a test. */
  Tags,
]);
export type Within = z.infer<typeof Within>;
