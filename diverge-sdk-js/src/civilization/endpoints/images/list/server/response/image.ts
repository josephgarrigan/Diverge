// One image in a Store of the civilization's, as its provider lists it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Identity } from "../../../../../agent_log/identity.js";
import { Reference } from "../../../../../../shared/containers/request/reference.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * One image the civilization owns: the provider whose Store it is in, and
 * what that provider's listing says of it — its digest, what was said
 * of it, its size, and when the civilization came to own it. No creator and
 * no tags: an image is no record of the civilization's, and the Store on a
 * provider is the civilization's own. The digest is what a template's image
 * names.
 */
export const Image = z.object({
  /** The provider whose Store of the civilization's holds it. */
  provider: Identity,
  /** The manifest digest, `<algorithm>:<hex>`: the whole of how it is named, with the provider. */
  digest: z.string(),
  /** Its size in BYTES, as the provider counts it against the Store's capacity. */
  bytes: z.number().int().nonnegative(),
  /** When the civilization came to own it, as the provider says: an RFC 3339 timestamp in UTC. */
  created: UtcDateTime,
  /** The platforms the image's manifest names, in the manifest's order: what the digest is for. */
  manifest_platforms: z.array(z.string()),
  /** The platforms the civilization holds of it on the provider. Equal to `manifest_platforms`, the image is whole. */
  platforms: z.array(z.string()),
  /** Where it was published from that provider. Absent when empty. */
  references: skipEmpty(z.array(Reference)),
});
export type Image = z.infer<typeof Image>;

/** Keyed by the provider and the digest: one image is one digest, owned once on a provider. */
export const key: Keyed<Image> = (image) => [image.provider, image.digest];
