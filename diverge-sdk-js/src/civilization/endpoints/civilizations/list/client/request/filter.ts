// What narrows a list of remote civilizations' records.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../creator/creator.js";
import { CivilizationId } from "../../../id.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over remote civilizations' records: every member optional, and
 * every one a condition a record passes or does not. In a list request it
 * narrows what the civilization sends; in a grant it is how far the grant
 * reaches. A member that lists candidates matches any one of them; an
 * empty list is absent.
 */
export const Filter = z.object({
  /** Any one of these IDs. */
  ids: skipEmpty(z.array(CivilizationId)),
  /** The remote at any one of these issuers. */
  issuers: skipEmpty(z.array(z.string())),
  /** Added by any one of these. */
  creators: skipEmpty(z.array(Creator)),
  /** Whether this civilization has a connection open to it now: `true`, its `connections` above `0`; `false`, at `0`; absent, either. */
  connected: z.boolean().optional(),
  /** Every one of these among its tags. */
  all_tags: skipEmpty(z.array(z.string())),
  /** At least one of these among its tags. */
  any_tags: skipEmpty(z.array(z.string())),
  /** Added at or after this. */
  created_from: UtcDateTime.optional(),
  /** Added at or before this. */
  created_to: UtcDateTime.optional(),
});
export type Filter = z.infer<typeof Filter>;
