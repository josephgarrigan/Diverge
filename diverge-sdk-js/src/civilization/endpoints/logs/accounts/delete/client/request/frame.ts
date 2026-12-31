// Deleting accounts' logs, from the oldest entry on.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { UtcDateTime } from "../../../../../../time.js";
import { Reference } from "../../../../../accounts/reference.js";

/**
 * Ask the civilization to delete the oldest entries of accounts' logs, or
 * every entry. The rules:
 *
 * 1. **Oldest first, always.** Each log is deleted from its first entry
 *    up to, and not including, the first entry past a limit. Nothing is
 *    deleted from between two entries that stay, so there is no first
 *    entry to name.
 * 2. **Both limits hold**, where both are given; with neither, the whole
 *    of each log goes.
 * 3. **What came before the request.** An entry kept once the request
 *    was let through stays, this request's own among them: an account
 *    that deletes its own log leaves the record that it did.
 * 4. **All or nothing.** Every account's entries go, in one transaction,
 *    or none do.
 * 5. **Numbers are never given again.** The next entry of a log is
 *    numbered past every one it has held, deleted or not.
 * 6. **A member this request does not name does not decode**, so a limit
 *    misnamed is never a log deleted whole.
 *
 * A log being read or watched is read and watched on: nothing says that
 * entries of it went.
 */
export const Frame = z.strictObject({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** Whose logs. At least one, and one written twice is one. None at all is an `Error`. */
  accounts: z.array(Reference),
  /** The last `logs_index` to delete, inclusive, in each account's own log; absent, no last. */
  logs_index_to: z.number().int().nonnegative().optional(),
  /** The latest `created` to delete, inclusive; absent, no latest. */
  created_to: UtcDateTime.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 195;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
