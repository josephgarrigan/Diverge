// What narrows a list of tools.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Key } from "../../../../../../shared/permission/tools/key.js";
import { Creator } from "../../../../../creator/creator.js";
import { Owner } from "../../../../../reference/owner.js";
import { Mode } from "../../../../../../shared/containers/info/mode.js";
import { Scope } from "../../../../../../shared/containers/info/scope.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over tools: every member optional, and every one given
 * a condition a tool passes or does not. In a list request it is
 * flattened into the request and narrows what the daemon sends; in a
 * grant it is read as a test. A filter with no member given passes
 * every tool.
 *
 * # Any one of, every one of
 *
 * A member that lists candidates matches a tool that is of any one
 * of them, owned by any one of them, was made by any one of them, or
 * is of any one of their modes or scopes; `agents` a tool every one
 * of them has; `all_tags` a tool that carries every one of them,
 * `any_tags` one that carries any one of them. An empty list is
 * absent, and matches every tool.
 *
 * As a grant's `within`: `tools` names records, and `all_tags` and
 * `any_tags` are the tags. Every other member narrows.
 */
export const Filter = z.object({
  /** Exactly these tools, each by what names it once and for all: its template and whose it is. See `shared.permission.tools.Key`. Absent when empty, and then any tool. */
  tools: skipEmpty(z.array(Key)),
  /** Of any one of these templates, by id. */
  ids: skipEmpty(z.array(z.string())),
  /** Owned by any one of these: an agent, by name or once and for all; nobody in particular; or another daemon — see `reference.Owner`. Absent when empty, and then any owner. */
  owners: skipEmpty(z.array(Owner)),
  /** Made by any one of these, directly: see `Creator`. Absent when empty, and then made by anybody. */
  creators: skipEmpty(z.array(Creator)),
  /** Of an image whose `mode` is any one of these, lazy or eager: see `Mode`. Absent when empty, and then either. */
  modes: skipEmpty(z.array(Mode)),
  /** Of an image whose `scope` is any one of these: see `Scope`. Absent when empty, and then any scope. */
  scopes: skipEmpty(z.array(Scope)),
  /** Whether some agent's last registration declared it, `true`, or none did, `false`; absent, either. */
  declared: z.boolean().optional(),
  /** Whether some agent's record lists it, `true`, or none does, `false`; absent, either. */
  listed: z.boolean().optional(),
  /** Had by every one of these agents, by name, either way. Absent when empty, and then by any agents, or none. */
  agents: skipEmpty(z.array(z.string())),
  /** Whether its container runs now — the tool has a `run` on its list item — `true`, or not, `false`; absent, either. */
  in_use: z.boolean().optional(),
  /** Every one of these among the tool's tags, as `tag` put them. Absent when empty, and then any tags. */
  all_tags: skipEmpty(z.array(z.string())),
  /** Any one of these among the tool's tags, as `tag` put them; with `all_tags`, both hold. Absent when empty, and then any tags. */
  any_tags: skipEmpty(z.array(z.string())),
  /** The earliest `created` to list, inclusive; absent, no earliest. */
  created_from: UtcDateTime.optional(),
  /** The latest `created` to list, inclusive; absent, no latest. */
  created_to: UtcDateTime.optional(),
});
export type Filter = z.infer<typeof Filter>;
