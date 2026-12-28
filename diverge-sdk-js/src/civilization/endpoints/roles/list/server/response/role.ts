// One role, as a list reports it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Creator } from "../../../../../../civilization/creator/creator.js";
import { Reference } from "../../../../../../civilization/endpoints/accounts/reference.js";
import { Grant } from "../../../../../../civilization/grant/grant.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * One role: its name, what it is for, its grants, the accounts that
 * hold it, its tags, when it was created and by whom. A list sends
 * them oldest created first.
 */
export const Role = z.object({
  /** The name. */
  name: z.string(),
  /** What the role is for, as its create or edit said. Absent, none. */
  description: z.string().optional(),
  /** The grants, as the create or the last edit gave them, in that order. Absent when empty, and then the role allows nothing. */
  grants: skipEmpty(z.array(Grant)),
  /** The accounts that hold it, in no order, each by its identity. Absent when empty. */
  accounts: skipEmpty(z.array(Reference)),
  /** Its tags, sorted bytewise. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
  /** When the create made it: an RFC 3339 timestamp in UTC. */
  created: UtcDateTime,
  /** Who created it, the direct maker. */
  creator: Creator,
});
export type Role = z.infer<typeof Role>;

/** Keyed by the name. */
export const key: Keyed<Role> = (role) => role.name;
