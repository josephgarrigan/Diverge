// Which record of its template a container is.

import { z } from "zod";
import { Owner } from "../../../civilization/key/owner.js";

/**
 * Which of the records made from its template a container is: the
 * caller's word, beside the template's id, for which one this is — an
 * agent's index, a tool's owner. The two together are the record's
 * own name — an agent's template and index, a tool's template and
 * owner.
 * Externally tagged, snake case, and laid flat beside `template`
 * wherever it is carried: `"index":3`, or `"owner":"template"`, or
 * `"owner":{"agent":{"template":…,"index":…}}`.
 */
export const Which = z.union([
  /** An agent's: its number among all the agents the caller ever made from the template, as its list item carries it. */
  z.strictObject({ index: z.number().int().nonnegative() }),
  /** A tool's, always: whose it is — the one agent it is for, or nobody in particular. See `Owner`. */
  z.strictObject({ owner: Owner }),
]);
export type Which = z.infer<typeof Which>;
