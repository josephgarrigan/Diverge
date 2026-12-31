// Deleting a tool template.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";

/**
 * Ask the civilization to delete a template, by id.
 *
 * The id is the one a `create` answered — the template's hash —
 * compared as the civilization compares ids and not read. A template any
 * tool is made from is not deleted, and the civilization says so with a
 * variant of its own, because a caller acts on it differently from a
 * failure: it deletes every tool of the template, each with a
 * `tools.delete`, and asks again.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The template, by its id: the hash of the template itself. */
  id: z.string(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 28;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
