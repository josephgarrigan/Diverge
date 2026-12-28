// The remote civilizations a grant lists.

import { z } from "zod";
import { CivilizationId } from "../../../civilization/endpoints/civilizations/id.js";

/**
 * Exactly the remote civilizations listed, as a grant's `within` names them: the
 * object `{"ids":[…]}`, one member and no other, so that it
 * decodes as neither the word `"any"` nor a tags test. Each is a remote civilization by the ID of the civilization's record of it.
 * It reaches those and no other, whatever their tags; one that does
 * not exist, or no longer does, is reached by nothing. An empty list
 * reaches nothing.
 */
export const Listed = z.strictObject({
  /** The remote civilizations reached. */
  ids: z.array(CivilizationId),
});

export type Listed = z.infer<typeof Listed>;
