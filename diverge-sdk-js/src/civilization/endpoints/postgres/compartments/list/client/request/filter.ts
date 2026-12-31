// What narrows a list of compartments.

import { z } from "zod";
import { UtcDateTime } from "../../../../../../time.js";
import { Compartment, Kind, Scope } from "../../../compartment.js";
import { skipEmpty } from "../../../../../../../wire/encode.js";

/**
 * The filter over compartments: every member optional, and every one
 * given a condition a compartment passes or does not. In a list
 * request it is flattened into the request and narrows
 * what the civilization sends. A filter with no member given passes every
 * compartment.
 *
 * # Any one of, every one of
 *
 * A member that lists candidates matches a compartment that is any
 * one of them; `all_tags` one that carries every one of them,
 * `any_tags` one that carries any one of them. An empty list is
 * absent, and matches every compartment.
 */
export const Filter = z.object({
  /** Exactly these, each as the civilization answers it: an agent by its template and index, never by name. */
  compartments: skipEmpty(z.array(Compartment)),
  /** Any one of these of a container's three: `"instance"`, `"template"`, `"image"`. */
  scopes: skipEmpty(z.array(Scope)),
  /** Of any one of these kinds of container. */
  kinds: skipEmpty(z.array(Kind)),
  /** Of any one of these templates, by id: a `template` compartment's own, an agent's `instance`'s agent template, a tool's `instance`'s tool template. Absent when empty, and then any. */
  templates: skipEmpty(z.array(z.string())),
  /** Of any one of these images, by digest: an `image` compartment's own. */
  images: skipEmpty(z.array(z.string())),
  /** Whether a delete would be allowed now, connections apart — `true` — or not, `false`; absent, either. */
  deletable: z.boolean().optional(),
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
