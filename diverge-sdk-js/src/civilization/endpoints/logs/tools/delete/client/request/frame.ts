// Deleting tools' logs, from the oldest entry on.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { UtcDateTime } from "../../../../../../time.js";
import { Tool } from "../../../../../../reference/tool.js";

/**
 * Ask the civilization to delete the oldest entries of tools' logs, or
 * every entry. The rules:
 *
 * 1. **Oldest first, always.** Each log is deleted from its first entry
 *    on, and never past the first entry past a limit, so there is no
 *    first entry to name.
 * 2. **Both limits hold**, where both are given; with neither, the whole
 *    of each log goes.
 * 3. **What came before the request.** An entry kept once the request
 *    was let through stays, this request's own among them: a tool
 *    that deletes its own log leaves the record that it did.
 * 4. **Nothing unfinished goes.** A log is deleted up to, and not
 *    including, its first call or read that is not finished by an entry
 *    that goes too: one still unanswered, or one whose result, error or
 *    interruption is past a limit, or past where the delete stops for
 *    another. So a call goes with what finished it, or stays with it.
 * 5. **A run goes whole, or its start stays.** Of the entries up to
 *    there, an `active` stays where its `inactive` does not go, and a
 *    `deployed` where its `undeployed` does not. At most one of each
 *    stays, and goes with its end in a later delete. Nothing else ever
 *    stays before an entry that went.
 * 6. **What stays within the limits is counted**, as `skipped`.
 * 7. **All or nothing.** Every tool's entries go, in one transaction,
 *    or none do. A tool goes on meanwhile, and its log is written: what
 *    is kept there during a delete never fails it, nor waits for it.
 * 8. **Numbers are never given again.** The next entry of a log is
 *    numbered past every one it has held, deleted or not.
 * 9. **A member this request does not name does not decode**, so a limit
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
  tools: z.array(Tool),
  /** The last `logs_index` to delete, inclusive, in each tool's own log; absent, no last. */
  logs_index_to: z.number().int().nonnegative().optional(),
  /** The latest time to delete, inclusive; absent, no latest. An entry's time is its `created`, and an error's, counted again, its `latest`. */
  created_to: UtcDateTime.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 196;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
