// One tool template, as the civilization lists it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../../time.js";
import { Creator } from "../../../../../../../civilization/creator/creator.js";
import type { Keyed } from "../../../../../../../shared/listing/keyed.js";
import { Shown } from "../../../shown.js";
import { skipEmpty } from "../../../../../../../wire/encode.js";

/**
 * One template of the caller's: its id, when it was made, who made it,
 * its tags, and the template, with its arguments where the request
 * asked for them. The tags are the caller's and not the template's:
 * not in it, and not in its hash.
 */
export const Listed = z.object({
  /** The id: the template's hash, as `templates` states it. */
  id: z.string(),
  /** When it was first made: by a create, or by the registration of the agent's program that first declared it. On the wire an RFC 3339 timestamp in UTC. A template made again — answered `Exists`, declared again, or made anew after a delete — keeps it, as it keeps its creator. */
  created: UtcDateTime,
  /** Who made it: the client, over an endpoint; the agent or the tool of the client's that did so through the civilization; or the agent whose program first declared it at its registration. One `Creator`, the direct maker; the maker's own maker is on the maker's list item. A template made again — answered `Exists`, declared again, or made anew after a delete — is the first maker's still. */
  creator: Creator,
  /** Its tags, sorted bytewise: what `tag` put on it and `untag` has not taken off. Absent when empty. */
  tags: skipEmpty(z.array(z.string())),
  /** The template: every member of it, as it was handed in, and its `arguments` only where the request said `"arguments": true`. See `Shown`. With the arguments it is the bytes the id is the hash of; without them it is not. */
  template: Shown,
});
export type Listed = z.infer<typeof Listed>;

/** Keyed by id. */
export const key: Keyed<Listed> = (listed) => listed.id;
