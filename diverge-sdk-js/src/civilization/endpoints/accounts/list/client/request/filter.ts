// What narrows a list of accounts.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../creator/creator.js";
import { Identity } from "../../../../../../shared/identity.js";
import { skipEmpty, skipFalse } from "../../../../../../wire/encode.js";

/**
 * The filter over accounts: every member optional, and every one given
 * a condition an account passes or does not. In a list request it is
 * flattened into the request and narrows what the civilization sends; in a
 * grant it is read as a test. A filter with no member given passes
 * everything. A member that lists candidates matches any one of them;
 * an empty list is absent, and matches everything.
 */
export const Filter = z.object({
  /** Any one of these identities. */
  identities: skipEmpty(z.array(Identity)),
  /**
   * `true`: only the account the request is served for. As a grant's
   * `within`, the account that holds the grant — so a role may allow
   * each account what it does to itself, and nothing over any other.
   * Absent, `false`, and every account.
   */
  self: skipFalse(z.boolean()),
  /** Holding any one of these roles, by name. */
  roles: skipEmpty(z.array(z.string())),
  /** Whether a client is connected as it now: `true`, or none, `false`; absent, either. */
  connected: z.boolean().optional(),
  /** Made by any one of these, directly. Absent when empty, and then made by anybody. */
  creators: skipEmpty(z.array(Creator)),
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
