// Whom a request is made of.

import { z } from "zod";
import { Identity } from "../../../../../agent_log/identity.js";
import { Agent } from "../../../../../reference/agent.js";
import { Tool } from "../../../../../reference/tool.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The accounts, agents and tools a request is made of, each named by itself
 * or by a tag. A party is addressed where any member names it. A
 * kind's tags are that kind's: `account_tags` name accounts and
 * nothing else, `agent_tags` agents, `tool_tags` tools: a tag an account and a tool both
 * carry addresses each only through its own member. A tag names every record
 * that carries it, those that come to carry it while the request is
 * pending included. What is named and the caller's `request` grant for
 * its kind does not reach is not addressed, and neither is a name that
 * names nothing; neither refuses the create. Every member may be left
 * out. A request that addresses nobody at all is refused.
 */
export const Only = z.strictObject({
  /** Accounts, each by its identity. */
  accounts: skipEmpty(z.array(Identity)),
  /** Every account that carries any of these tags. */
  account_tags: skipEmpty(z.array(z.string())),
  /** Agents, each by its name, or its template and index. */
  agents: skipEmpty(z.array(Agent)),
  /** Every agent that carries any of these tags. */
  agent_tags: skipEmpty(z.array(z.string())),
  /** Tools, each by its template and its owner. Another daemon's tool is asked nothing, and one named here is not addressed. */
  tools: skipEmpty(z.array(Tool)),
  /** Every tool that carries any of these tags. */
  tool_tags: skipEmpty(z.array(z.string())),
});
export type Only = z.infer<typeof Only>;

/**
 * Whom a request is made of: the string `"all"` — every account, every
 * agent and every tool the caller's `request` grants reach, and no other — or `{"only": {…}}`, the accounts, agents and tools
 * named.
 */
export const To = z.union([z.literal("all"), z.strictObject({ only: Only })]);
export type To = z.infer<typeof To>;
