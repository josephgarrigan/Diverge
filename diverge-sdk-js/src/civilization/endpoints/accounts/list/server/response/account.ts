// One account, as a list reports it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../../civilization/creator/creator.js";
import { Identity } from "../../../../../../shared/identity.js";
import { Authorizer } from "../../../../../authorizer/authorizer.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { skipEmpty, skipFalse } from "../../../../../../wire/encode.js";

/**
 * One account: its identity, what it is for, its authorizer,
 * whether a client is connected as it now, its tags, when it was
 * created and by whom, and whether the civilization's configuration names it
 * an administrator, every request of which is authorized, whatever its
 * authorizer. A list sends them oldest created first.
 */
export const Account = z.object({
  /** The identity the account is: the `(issuer, subject)` a client's token establishes. */
  identity: Identity,
  /** What the account is for, as its create or edit said. Absent, none. */
  description: z.string().optional(),
  /** What authorizes every request it puts to the civilization: see `authorizer`. Of an administrator, what will once it is one no more. */
  authorizer: Authorizer,
  /** Whether a client is connected as it now. */
  connected: z.boolean(),
  /** When that last changed; absent for one never connected as. */
  last_connected: UtcDateTime.optional(),
  /** Its tags, sorted bytewise. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
  /** When it was made: an RFC 3339 timestamp in UTC. */
  created: UtcDateTime,
  /** Who created it, the direct maker. Absent for one the civilization made itself, for an administrator its configuration names. */
  creator: Creator.optional(),
  /** Whether the civilization's configuration names the identity an administrator. Absent, false. */
  admin: skipFalse(z.boolean()),
});
export type Account = z.infer<typeof Account>;

/** Keyed by the identity, which never changes: another identity is another account. */
export const key: Keyed<Account> = (account) => account.identity;
