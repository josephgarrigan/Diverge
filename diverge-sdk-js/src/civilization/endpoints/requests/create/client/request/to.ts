// Whom a request is made of.

import { z } from "zod";
import { Identity } from "../../../../../agent_log/identity.js";
import { Agent } from "../../../../../reference/agent.js";
import { Tool } from "../../../../../reference/tool.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The accounts, agents and tools a request is made of, each named by
 * itself or by a tag. The rules:
 *
 * 1. **Any of them.** A party is addressed where any member names
 *    it: by itself, or by a tag it carries.
 * 2. **A kind's tags are that kind's.** `account_tags` name accounts
 *    and nothing else, `agent_tags` agents, `tool_tags` tools: a tag
 *    an account and a tool both carry addresses each only through its
 *    own member.
 * 3. **A tag names every record that carries it**, those that come to
 *    carry it after the create included, for as long as the request
 *    is pending.
 * 4. **A name that names nothing** addresses nobody, and refuses
 *    nothing. A request that addresses nobody at all — every member
 *    empty included — is refused: see `create`.
 *
 * Every member may be left out, and is then empty.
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
  /** Tools, each by its template and its owner. */
  tools: skipEmpty(z.array(Tool)),
  /** Every tool that carries any of these tags. */
  tool_tags: skipEmpty(z.array(z.string())),
});
export type Only = z.infer<typeof Only>;

/**
 * Whom a request is made of. Snake case on the wire: the string
 * `"all"`, or `{"only": {…}}`.
 */
export const To = z.union([z.literal("all"), z.strictObject({ only: Only })]);
export type To = z.infer<typeof To>;
