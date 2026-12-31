// What narrows a list of the civilization's identities.

import { z } from "zod";
import { Identity as Named } from "../../../../../../shared/identity.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over the civilization's identities: every member optional, and
 * every one given a condition an identity passes or does not. In a
 * list request it is flattened into the request and
 * narrows what the civilization sends. A filter with no member given passes every identity.
 *
 * # Any one of, every one of
 *
 * A member that lists candidates matches an identity that is any one of
 * them. An empty list is absent, and matches every identity.
 */
export const Filter = z.object({
  /** Exactly these identities, each by its issuer and its subject together. Absent when empty, and then any identity. */
  identities: skipEmpty(z.array(Named)),
  /** At any one of these issuers. */
  issuers: skipEmpty(z.array(z.string())),
  /** Any one of these subjects, at whichever issuer. */
  subjects: skipEmpty(z.array(z.string())),
  /** Every one of these among the identity's tags. */
  all_tags: skipEmpty(z.array(z.string())),
  /** At least one of these among the identity's tags. */
  any_tags: skipEmpty(z.array(z.string())),
});
export type Filter = z.infer<typeof Filter>;
