// Which kinds of item a logs read is narrowed to.

import { z } from "zod";
import { ItemType } from "./item_type.js";

/** Only these kinds: an item whose kind is any one of those listed; an empty list sends nothing. */
export const Include = z.object({ include: z.array(ItemType), exclude: z.undefined().optional() });
export type Include = z.infer<typeof Include>;

/** Every kind but these: an item whose kind is none of those listed; an empty list sends every item. */
export const Exclude = z.object({ exclude: z.array(ItemType), include: z.undefined().optional() });
export type Exclude = z.infer<typeof Exclude>;

/** No narrowing by kind: neither member is there. */
export const Every = z.object({ include: z.undefined().optional(), exclude: z.undefined().optional() });
export type Every = z.infer<typeof Every>;

/**
 * The kinds of item a logs read sends: those listed, every one but
 * those listed, or every one — `Include`, `Exclude` or `Every`, tried
 * in that order. In a request these are the request's own members,
 * `include` and `exclude`, and not an object beneath one. One or the
 * other: a request holding both does not decode, and one holding
 * neither is narrowed by kind not at all. A kind is its name, as the
 * item's own `type` carries it; one the log read does not have is
 * listed to no effect.
 */
export const Types = z.union([Include, Exclude, Every]);
export type Types = z.infer<typeof Types>;

/** Whether `types` admits an item whose kind is `name`. */
export function admits(types: Types, name: string): boolean {
  if (types.include !== undefined) {
    return types.include.some((kind) => kind === name);
  }
  if (types.exclude !== undefined) {
    return !types.exclude.some((kind) => kind === name);
  }
  return true;
}
