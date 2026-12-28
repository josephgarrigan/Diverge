// The kinds of item a command log holds, by name.

import { z } from "zod";
import type { Item } from "./item.js";

/** One kind of `Item`, as its `type` names it. */
export const ItemType = z.enum(["command"]);
export type ItemType = z.infer<typeof ItemType>;

/** The kind of `item`. */
export function of(item: Item): ItemType {
  return item.type;
}

/** The kind's name, as `type` carries it on the wire. */
export function name(type: ItemType): string {
  return type;
}
