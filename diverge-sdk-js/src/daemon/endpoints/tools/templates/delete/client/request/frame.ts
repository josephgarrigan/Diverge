// Deleting a tool template.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";

/**
 * Ask the daemon to delete a template, by id.
 *
 * The id is the one a `create` answered — the template's hash —
 * compared as the daemon compares ids and not read. A template any
 * tool is made from is not deleted, and the daemon says so with a
 * variant of its own, because a caller acts on it differently from a
 * failure: no request deletes a tool, so the caller asks again once
 * no agent declares the template or lists it and no connect is open
 * on a tool of it.
 */
export const Frame = z.object({
  /** The template, by its id: the hash of the template itself. */
  id: z.string(),
  /** Served by another daemon: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 28;

/** The payload: the tag, then the frame as JSON, as every request of the daemon's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
