// Every tool template, the templates of the tools the agent that
// asks has, the templates listed, or only these.

import { z } from "zod";
import { Tags } from "../tags.js";
import { Listed } from "./listed.js";

/**
 * How far a grant over tool templates reaches: every tool template
 * there is, the templates of the tools the agent holding the grant
 * has, the templates listed, or only those the `Tags` let through.
 * Flat on the wire: the string `"any"`, the string `"attached"`, the
 * object `{"ids":[…]}`, or the tags object as it is. No word is an
 * object, and neither object decodes as the other, so the four
 * shapes never collide; a string that is neither word does not
 * decode.
 *
 * # `attached` is the templates of the tools the agent has
 *
 * A word no grant of the civilization's own has: it names nothing and
 * reaches the tool templates on the other side from the container
 * that holds the grant. The rules:
 *
 * 1. **The template of every tool the agent has.** Held by an
 *    agent's container, it reaches the template each tool the agent
 *    has is made from, whether or not that tool is running, judged
 *    at every request. The tools an agent has are those
 *    `tools.Within` states: those whose templates its latest
 *    registration declared, and those its record lists.
 * 2. **This civilization's tools only.** A tool another civilization runs has no
 *    template here, and the word reaches none for it.
 * 3. **Held by a tool's container**, it reaches nothing: agents have
 *    tools, and no tool has one. The agent templates have the same
 *    word the other way: see `agents_templates.Within`.
 * 4. **Every action, and tagging.** It is a reach as any is: of an
 *    `Over` grant, of an `Attach` grant and of a tagging grant alike.
 * 5. **No template of its own.** A container's own template is not
 *    reached by the word, and there is no `self` over templates.
 *
 * # `{"ids":[…]}` is exactly the templates listed
 *
 * The kind's own `Listed`: each a template by its id. It reaches
 * those templates and no other, whatever their tags; one that does
 * not exist, or no longer does, is reached by nothing. An empty list
 * reaches nothing.
 *
 * The shapes are tried in order: a word, then the list, then the
 * tags. The list requires its one member and the tags refuse it, so
 * an object is one or the other and never both.
 */
export const Within = z.union([
  /** Every tool template: the string `"any"`. */
  z.literal("any"),
  /** The templates of the tools the agent has: the string `"attached"`. */
  z.literal("attached"),
  /** Exactly the templates listed: the object `{"ids":[…]}`. */
  Listed,
  /** Only the templates the tags let through, as a test. */
  Tags,
]);
export type Within = z.infer<typeof Within>;
