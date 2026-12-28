// One identity, as a list answers it.

import { z } from "zod";

/** Where an identity is kept: in the civilization's database, in a file on its host and not in its database, or in neither: `missing`, known by the tags on it or by a record of a remote civilization that names it as our account there. */
export const Source = z.enum(["postgres", "filesystem", "missing"]);
export type Source = z.infer<typeof Source>;

/** One identity the civilization has, or knows of and is missing: its issuer, its subject, the tags the civilization keeps on it, and where it is kept. No token is ever answered. */
export const Identity = z.object({
  /** The issuer, exactly as its tokens' `iss` names it. */
  issuer: z.string(),
  /** The subject: its tokens' `sub`. */
  subject: z.string(),
  /** The tags on it, sorted; none where it has none. */
  tags: z.array(z.string()),
  /** Where it is kept. */
  source: Source,
});
export type Identity = z.infer<typeof Identity>;
