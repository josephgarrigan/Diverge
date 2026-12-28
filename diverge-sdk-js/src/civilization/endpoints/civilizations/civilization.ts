// One remote civilization's record, as this civilization reports it.

import { z } from "zod";
import { UtcDateTime } from "../../time.js";
import { Creator } from "../../creator/creator.js";
import { CivilizationId } from "./id.js";
import { Identity } from "../../../shared/identity.js";
import type { Keyed } from "../../../shared/listing/keyed.js";

/**
 * One remote civilization this civilization reaches: a record of one account of ours
 * there. The rules:
 *
 * 1. The ID is how a relay, and an agent's listing of a tool the
 *    remote runs, name it: the hash of `civilization` and `identity` — see
 *    `CivilizationId` — so neither ever changes. The description, the
 *    address and the tags do.
 * 2. The remote is `civilization`, the identity the remote civilization answers a
 *    handshake as. Several records may name the same remote: each is
 *    another account of ours there.
 * 3. Ours is `identity`, the identity this civilization presents to it, one
 *    of the host's, from whatever issuer: it need not be the
 *    remote's.
 * 4. Reached by dialling `address`, over a pool of connections the
 *    civilization keeps to it: see the rules of `civilization.endpoints.civilizations`.
 */
export const Civilization = z.object({
  /** The ID: what it reaches and as whom, hashed. Unique among the records. */
  id: CivilizationId,
  /** What it is, in the caller's words; empty where none was given. */
  description: z.string(),
  /** The remote civilization, by the identity it answers as. */
  civilization: Identity,
  /** The identity this civilization presents to it: our account there. */
  identity: Identity,
  /** Where it is dialled: `host:port`, or a URL with a scheme of its own, as the caller wrote it. Empty where none was given: the remote is not reached until one is. */
  address: z.string(),
  /** The tags on it, sorted. */
  tags: z.array(z.string()),
  /** When it was added. */
  created: UtcDateTime,
  /** Who added it. */
  creator: Creator,
  /** How many connections this civilization has open to it now: those it keeps, whether or not anything uses them, and `0` while the remote is not reached or the record has no address. */
  connections: z.number().int().nonnegative(),
});
export type Civilization = z.infer<typeof Civilization>;

/** Keyed by the ID. */
export const key: Keyed<Civilization> = (civilization) => civilization.id;
