// What a link is to.

import { z } from "zod";
import { Remote } from "../reference/remote.js";
import type { Tab } from "./tab.js";

/** An index: a whole number, never negative. */
const Index = z.number().int().nonnegative();

/** An agent, once and for all: its template and its index. */
export const Agent = z.strictObject({
  /** The template the agent was made from, by id. */
  template: z.string(),
  /** Its number among the agents ever made from that template. */
  index: Index,
});
export type Agent = z.infer<typeof Agent>;

/**
 * The thing a link is to, named once and for all: rule 3 of `link`.
 * The Rust's enum, told apart here by `type`.
 */
export const Target = z.discriminatedUnion("type", [
  /** An account, by its identity. */
  z.strictObject({ type: z.literal("account"), issuer: z.string(), subject: z.string() }),
  /** An agent. */
  z.strictObject({ type: z.literal("agent"), template: z.string(), index: Index }),
  /** A tool of the daemon the link is read against, by its template and whose it is. */
  z.strictObject({
    type: z.literal("tool"),
    /** The tool template, by id. */
    template: z.string(),
    /** The one agent it is for, where its image's scope is `instance`; absent where it is `template`. */
    agent: Agent.optional(),
  }),
  /** Another daemon's tool, which an agent of the daemon the link is read against lists. */
  z.strictObject({
    type: z.literal("remote_tool"),
    /** The tool template, by id. */
    template: z.string(),
    /** Where the tool is: the daemon, by the ID of the record the daemon the link is read against keeps of it, the way beyond it, and the agent it is for there, as the listing names it. */
    remote: Remote,
  }),
]);
export type Target = z.infer<typeof Target>;

/** The family's word, as a link writes it, by the target's type. */
export const FAMILY = {
  account: "accounts",
  agent: "agents",
  tool: "tools",
  remote_tool: "remote-tools",
} as const satisfies Record<Target["type"], string>;

/**
 * Whether a thing of the target's kind has the tab: rule 4. Whether
 * this one does — a tool whose image declares no frontend has none —
 * is found when the link is pressed.
 */
export function has(target: Target, tab: Tab): boolean {
  switch (target.type) {
    case "account":
    case "remote_tool":
      return tab === "logs";
    case "agent":
      return tab !== "frontend";
    case "tool":
      return true;
  }
}
