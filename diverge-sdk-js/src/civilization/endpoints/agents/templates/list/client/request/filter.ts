// What narrows a list of agent templates.

import { z } from "zod";
import { UtcDateTime } from "../../../../../../time.js";
import { Creator } from "../../../../../../creator/creator.js";
import { skipEmpty } from "../../../../../../../wire/encode.js";

/**
 * The filter over agent templates: every member optional, and every one given
 * a condition a template passes or does not. It is
 * flattened into the request and narrows what the civilization sends. A filter with no member given passes
 * everything. A member that lists candidates matches any one of them;
 * an empty list is absent, and matches everything.
 */
export const Filter = z.object({
  /** Any one of these ids. */
  ids: skipEmpty(z.array(z.string())),
  /** Made by any one of these, directly. Absent when empty, and then made by anybody. */
  creators: skipEmpty(z.array(Creator)),
  /** Whether some agent of the caller's was made from it: `true`, or none, `false`; absent, either. */
  in_use: z.boolean().optional(),
  /** Listing any one of these tool templates among its `tools`, by id: what a tool template's `delete` answers `in_use` for. Absent when empty, and then whatever tools it lists, or none. */
  tool_templates: skipEmpty(z.array(z.string())),
  /** Every one of these among the thing's tags. Absent when empty, and then any tags. */
  all_tags: skipEmpty(z.array(z.string())),
  /** Any one of these among the thing's tags; with `all_tags`, both hold. Absent when empty. */
  any_tags: skipEmpty(z.array(z.string())),
  /** The earliest `created` to list, inclusive; absent, no earliest. */
  created_from: UtcDateTime.optional(),
  /** The latest `created` to list, inclusive; absent, no latest. */
  created_to: UtcDateTime.optional(),
});
export type Filter = z.infer<typeof Filter>;
