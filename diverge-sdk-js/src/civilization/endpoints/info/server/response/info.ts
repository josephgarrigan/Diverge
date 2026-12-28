// What the civilization says it is.

import { z } from "zod";

/**
 * What the civilization says it is: its version. A member this version does
 * not know is ignored, so a newer civilization's answer is read rather than
 * refused.
 */
export const Info = z.object({
  /** The civilization's version, `MAJOR.MINOR.PATCH`: the revision of the protocol it speaks. */
  version: z.string(),
});
export type Info = z.infer<typeof Info>;
