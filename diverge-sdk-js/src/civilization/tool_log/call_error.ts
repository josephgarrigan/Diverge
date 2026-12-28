// A tool call that failed, as the tool's log keeps it.

import { z } from "zod";
import * as shared from "../../shared/error.js";

/**
 * A `Call` the tool did not answer: it could not be started, or the
 * exchange failed — in the words the civilization has.
 */
export const CallError = z.object({
  /** The call's `logs_index`. */
  call: z.number().int().nonnegative(),
  /** The error, whole. */
  error: shared.Error,
});
export type CallError = z.infer<typeof CallError>;
