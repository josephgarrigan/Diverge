// One exposure, as a get and a list answer it.

import { z } from "zod";
import { Identity } from "../agent_log/identity.js";
import { Door } from "./door.js";

/**
 * What one `Expose` of a tool came to: the door, the provider and the
 * path it has, and either its URL or why it has none. A tool's
 * exposures are its template's, in order.
 */
export const Exposure = z.object({
  /** Which door. */
  door: Door,
  /** The provider it is exposed on, or would be. Absent where the entry names none and none qualifies. */
  provider: Identity.optional(),
  /** The last part of its URL: the entry's own, or the one the civilization derived. */
  path: z.string(),
  /** The whole URL, while the exposure is open. Absent while it is not. */
  url: z.string().optional(),
  /** Why the exposure is not open, in a sentence, while it is not. Absent while it is. */
  closed: z.string().optional(),
});
export type Exposure = z.infer<typeof Exposure>;
