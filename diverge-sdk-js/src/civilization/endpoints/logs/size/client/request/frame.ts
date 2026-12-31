// How much disk logs take up.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Subject } from "../../../subject.js";

/**
 * Ask the civilization how much disk logs take up, in bytes, in its
 * database. The rules:
 *
 * 1. **With nobody named, everything.** All the database keeps for every
 *    log together: the entries, their indexes, and the space entries
 *    deleted have left, which the database fills again with later ones.
 *    So a delete need not make it smaller at once.
 * 2. **With some named, their entries.** What the entries of those logs
 *    take up as they are stored, compressed where the database
 *    compressed them, all of them together. Indexes and space left by
 *    what was deleted are nobody's, and are not in it: the sizes of
 *    every log named one by one come to less than rule 1's.
 * 3. **One named twice is counted once**, and an empty list is `0`.
 * 4. **What is kept, as it stands.** What is not yet written to the
 *    database is not counted.
 * 5. **A member this request does not name does not decode.**
 */
export const Frame = z.strictObject({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** Whose logs, each named as `logs list` names one. Agents, tools and accounts may be named together. Absent, every log. */
  of: z.array(Subject).optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 198;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
