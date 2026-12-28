// An error the civilization met keeping a tool, as the tool's log keeps it.

import { z } from "zod";
import * as shared from "../../shared/error.js";
import { UtcDateTime } from "../time.js";

/**
 * An error of the civilization's own, met keeping the tool — kept under its
 * own member so nothing in it is mistaken for the item's `type`.
 *
 * The same error kept again with nothing between is counted on this
 * one, as an agent's log counts it: see the agent log's `Error`.
 */
export const Error = z.object({
  /** The error, whole. */
  error: shared.Error,
  /** How many times in a row the log kept it: `1` for once. */
  count: z.number().int().nonnegative(),
  /** When the log kept it last: an RFC 3339 timestamp in UTC, as `created` is. */
  latest: UtcDateTime,
});
export type Error = z.infer<typeof Error>;
