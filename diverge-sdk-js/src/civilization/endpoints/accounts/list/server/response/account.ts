// One account, as a list reports it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../../civilization/creator/creator.js";
import { Identity } from "../../../../../../shared/identity.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { skipEmpty, skipFalse } from "../../../../../../wire/encode.js";

/**
 * One account: its identity, what it is for, the roles it holds,
 * whether a client is connected as it now, its tags, when it was
 * created and by whom, and whether the civilization's configuration names it
 * an administrator, which holds every grant there is, whatever its
 * roles. A list sends them oldest created first.
 */
export const Account = z.object({
  /** The identity the account is: the `(issuer, subject)` a client's token establishes. */
  identity: Identity,
  /** What the account is for, as its create or edit said. Absent, none. */
  description: z.string().optional(),
  /** The roles it holds, by name, sorted bytewise. Absent when empty. */
  roles: skipEmpty(z.array(z.string())),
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
