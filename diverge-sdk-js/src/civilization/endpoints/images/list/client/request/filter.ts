// What narrows a list of images.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { Identity } from "../../../../../agent_log/identity.js";
import { skipEmpty } from "../../../../../../wire/encode.js";

/**
 * The filter over the images in the civilization's Stores: every member
 * optional, and every one given a condition an image passes or does
 * not. In a list request it is flattened into the
 * request and narrows what the civilization sends. A filter with no
 * member given passes every image.
 *
 * # Any one of
 *
 * A member that lists candidates matches an image that is any one of
 * them, or is held by any one of them. An empty list is absent, and
 * matches every image.
 */
export const Filter = z.object({
  /** In the civilization's Store on any one of these providers. */
  providers: skipEmpty(z.array(Identity)),
  /** Any one of these digests, `<algorithm>:<hex>`, on whichever provider. */
  digests: skipEmpty(z.array(z.string())),
  /** The earliest `created` to list, inclusive; absent, no earliest. */
  created_from: UtcDateTime.optional(),
  /** The latest `created` to list, inclusive; absent, no latest. */
  created_to: UtcDateTime.optional(),
});
export type Filter = z.infer<typeof Filter>;
