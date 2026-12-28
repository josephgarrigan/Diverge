// Every agent template, the templates of the agents that have the
// tool that asks, the templates listed, or only these.

import { z } from "zod";
import { Tags } from "../tags.js";
import { Listed } from "./listed.js";

/**
 * How far a grant over agent templates reaches: every agent template
 * there is, the templates of the agents that have the tool holding
 * the grant, the templates listed, or only those the `Tags` let
 * through. Flat on the wire: the string `"any"`, the string
 * `"attached"`, the object `{"ids":[…]}`, or the tags object as it
 * is. No word is an object, and neither object decodes as the other,
 * so the four shapes never collide; a string that is neither word
 * does not decode.
 *
 * # `attached` is the templates of the agents that have the tool
 *
 * A word no grant of the civilization's own has: it names nothing and
 * reaches the agent templates on the other side from the container
 * that holds the grant. The rules:
 *
 * 1. **The template of every agent that has the tool.** Held by a
 *    tool's container, it reaches the template each agent that has
 *    the tool was made from, whether or not that agent is active,
 *    judged at every request. The agents that have a tool are those
 *    `agents.Within` states: those whose latest registration declared
 *    its template, and those whose record lists it.
 * 2. **Held by an agent's container**, it reaches nothing: agents
 *    have tools, and no agent has an agent. The tool templates have
 *    the same word the other way: see `tools_templates.Within`.
 * 3. **Every action, and tagging.** It is a reach as any is: of an
 *    `Over` grant and of a tagging grant alike.
 * 4. **No template of its own.** A container's own template is not
 *    reached by the word, and there is no `self` over templates.
 *
 * # `{"ids":[…]}` is exactly the templates listed
 *
 * The kind's own `Listed`: each a template by its id. It reaches
 * those templates and no other, whatever their tags; one that does
 * not exist, or no longer does, is reached by nothing. An empty list
 * reaches nothing.
 */
export const Within = z.union([
  /** Every agent template: the string `"any"`. */
  z.literal("any"),
  /** The templates of the agents that have the tool: the string `"attached"`. */
  z.literal("attached"),
  /** Exactly the templates listed: the object `{"ids":[…]}`. */
  Listed,
  /** Only the templates the tags let through, as a test. */
  Tags,
]);
export type Within = z.infer<typeof Within>;
