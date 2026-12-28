// What records a remote civilization.

import { z } from "zod";

/**
 * The actions over remote civilizations that make a record where there was none.
 * Snake case on the wire: `"add"`.
 *
 * - `add`: Record a remote civilization, as `civilizations.add` does.
 */
export const Make = z.enum(["add"]);
export type Make = z.infer<typeof Make>;
