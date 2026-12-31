// Which authorizer.

import { z } from "zod";
import { Agent } from "../key/exact/agent.js";
import type { Tool } from "../key/tool.js";

/** The string `"admin"`. */
export const Admin = z.literal("admin");
export type Admin = z.infer<typeof Admin>;

/** The string `"none"`. */
export const Nothing = z.literal("none");
export type Nothing = z.infer<typeof Nothing>;

/** A tool one agent owns, as an authorizer names it. */
export const Instance = z.strictObject({
  /** The tool template, by id. */
  template: z.string(),
  /** The agent that owns the tool, once and for all. */
  agent: Agent,
});
export type Instance = z.infer<typeof Instance>;

/** The one tool of a template, as an authorizer names it. */
export const Template = z.strictObject({
  /** The tool template, by id. */
  template: z.string(),
});
export type Template = z.infer<typeof Template>;

/**
 * What authorizes the requests of whoever names it: see the rules in
 * `authorizer`. Untagged JSON, one of four: `"admin"`; `"none"`;
 * `{"template":…,"agent":{"template":…,"index":…}}`;
 * `{"template":…}`. An object with any other member is none.
 */
export const Authorizer = z.union([
  /** Everything is authorized, and nothing is asked. */
  Admin,
  /** Nothing is authorized, and nothing is asked. */
  Nothing,
  /** A tool one agent owns: of a template whose image's `scope` is `instance`. It must exist already. */
  Instance,
  /** The one tool of a template whose image's `scope` is `template`. It is made if there is none. */
  Template,
]);
export type Authorizer = z.infer<typeof Authorizer>;

/** The tool an authorizer is, once and for all; `undefined` for `"admin"` and `"none"`, which are no tool. */
export function tool(authorizer: Authorizer): Tool | undefined {
  if (authorizer === "admin" || authorizer === "none") {
    return undefined;
  }
  return {
    template: authorizer.template,
    owner: "agent" in authorizer ? { agent: { template: authorizer.agent.template, index: authorizer.agent.index } } : "template",
  };
}
