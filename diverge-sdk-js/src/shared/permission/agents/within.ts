// Every agent, the agents that have the tool that asks, the agent
// itself, those never active, the agents listed, or only these.

import { z } from "zod";
import { Tags } from "../tags.js";
import { Listed } from "./listed.js";

/**
 * How far a grant over agents reaches: every agent there is, the
 * agents that have the tool holding the grant, the agents that have
 * never been active, the agents listed, or only those the `Tags` let
 * through; or the one agent that holds the grant. Flat on the wire:
 * the string `"any"`, the string `"attached"`, the string `"self"`,
 * the string `"never_active"`, the object `{"agents":[…]}`, or the
 * tags object as it is. No word is an object, and neither object
 * decodes as the other, so the six shapes never collide; a string
 * that is none of the words does not decode.
 *
 * # `self` is the agent that holds the grant
 *
 * The word names nothing and reaches exactly one record: the agent
 * whose container declared the grant. The rules:
 *
 * 1. **Held by an agent's container**, it reaches that agent and no
 *    other, whatever its tags, its tools or its activity, judged at
 *    every request.
 * 2. **Held by a tool's container**, it reaches nothing: a tool is no
 *    agent. Tools have the same word for a tool's own record: see
 *    `tools.Within`.
 * 3. **Not `attached`.** `attached` reaches the other side, and never
 *    the container that holds the grant.
 * 4. **Every action, and tagging.** It is a reach as any is: of an
 *    `Over` grant and of a tagging grant alike.
 *
 * # `attached` is the agents that have the tool
 *
 * A word no grant of the civilization's own has: it names nothing and
 * reaches the records on the other side from the container that
 * holds the grant. Over agents, that is the agents that have the
 * tool that holds the grant, judged at every request, whether or not
 * any of them is active. An agent has a tool where its latest
 * registration declared the tool's template, or its record lists it:
 * for a tool of the `instance` scope that is the one agent it is for,
 * and for a tool of the `template` scope every agent that has it. A
 * tool that may `message` within `attached` may message its own
 * agents and no other, whatever their tags, which is what a tool that
 * answers to its agents asks for. Held by an agent's container it
 * reaches nothing: agents have tools, and no agent has an agent.
 * Tools have the same word the other way: see `tools.Within`.
 *
 * # `never_active` is the agents that have never run
 *
 * Every agent no container has ever been started for — no
 * `last_active` — judged per agent at every request, so an agent
 * leaves this reach the moment it first runs, and is reached after
 * only if another grant reaches it (`attached`, once it has the
 * tool). What a tool asks for that must reach agents before any of
 * them has it: to look one up, list them, or send one its first
 * message. The civilization judges it as its own grant over agents whose
 * filter is `{"active": "never"}`.
 *
 * # `{"agents":[…]}` is exactly the agents listed
 *
 * The one form that names anything, and it names agents only: each a
 * `Key`, the template and index that are one agent's on the civilization
 * holding it. It reaches those agents and no other, whatever their
 * tags, their tools or their activity, judged at every request; one
 * that does not exist, or no longer does, is reached by nothing.
 * What a tool asks for whose arguments are themselves a list of
 * agents — the program declares, at its registration, the agents its
 * arguments gave it, and is held to them. The list is one civilization's:
 * an index is counted by the civilization that made the agent, so a
 * declaration that lists agents is computed from the arguments at
 * every registration and is never a constant of the image. An empty
 * list reaches nothing.
 */
export const Within = z.union([
  /** Every agent: the string `"any"`. */
  z.literal("any"),
  /** The agents that have the tool: the string `"attached"`. */
  z.literal("attached"),
  /** The agent that holds the grant: the string `"self"`. */
  z.literal("self"),
  /** The agents that have never been active: the string `"never_active"`. */
  z.literal("never_active"),
  /** Exactly the agents listed: the object `{"agents":[…]}`. */
  Listed,
  /** Only the agents the tags let through, as a test. */
  Tags,
]);
export type Within = z.infer<typeof Within>;
