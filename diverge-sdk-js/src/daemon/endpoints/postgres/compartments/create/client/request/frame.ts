// Making a compartment before any connection has.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { Compartment } from "../../../compartment.js";

/**
 * Ask the daemon to make a compartment before any connection has:
 * its record, its role and its database, exactly as the first
 * connection that names it would. The rules, in order:
 *
 * 1. `forbidden` with no `create` grant at all.
 * 2. A compartment on record already is `exists`, or `forbidden`
 *    where the grants do not reach it; nothing changes.
 * 3. `not_found` where what the compartment would be of is not
 *    there: an `instance`'s agent, tool or dependency tool; a
 *    `template`'s template — an agent's or a tool's that is not
 *    deleted, a dependency template's body; an `image` no template
 *    there is contains. What it is of is also what states its kind.
 * 4. `forbidden` where the grants do not reach it, judged as the
 *    compartment it would be: with no tag, since it has none yet. A
 *    grant that reaches by tag alone reaches no compartment unmade.
 * 5. Else `created`.
 */
export const Frame = z.object({
  /** Which compartment. An agent is named by its name or by its template and index. */
  compartment: Compartment,
  /** Served by another daemon: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 175;

/** The payload: the tag, then the frame as JSON, as every request of the daemon's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
