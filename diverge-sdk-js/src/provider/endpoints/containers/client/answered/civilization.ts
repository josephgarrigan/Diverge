// What the proxy answers the provider's half of a civilization connection
// with.

import type { Answered } from "../answered.js";
import * as civilization from "../../../../../shared/containers/civilization/client/frame.js";

/**
 * One client frame the program sent on the connection, owned: what
 * the provider's half of the pair carries, in the order the program
 * sent them. Nothing refuses.
 */
export const Civilization: Answered<civilization.Owned, never> = (payload) => ({ item: civilization.decode(payload) });
