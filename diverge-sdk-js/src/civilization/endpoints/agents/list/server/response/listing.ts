// One tool an agent's record lists.

import { z } from "zod";

/**
 * One entry of an agent's `tools`: the empty object `{}`. The entry's
 * key, the id of the tool template, is all there is to say of it: an
 * object with any member does not decode.
 *
 * Whose the tool is, is not said here: its template's image says — the
 * agent's own where its `scope` is `instance`, and the one every agent
 * shares where it is `template`.
 */
export const Listing = z.strictObject({});
export type Listing = z.infer<typeof Listing>;
