// A civilizations edit request.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { CivilizationId } from "../../../id.js";

/**
 * Ask the civilization to change a record's description, its address, or
 * both, by its ID: each given replaces the record's; each absent is
 * left. Nothing else of a record changes: what it reaches and as whom
 * is its ID — see `CivilizationId` — so reaching another civilization, or as
 * another account, is a delete and an add, with another ID, and its
 * tags change by tag and untag. A request naming any other member
 * does not parse.
 *
 * An address changed is where the next connection is dialled. A
 * connection dialled at the one before carries what is open on it to
 * its end, is used for something new only where there is no other,
 * and is closed once nothing is open on it — or at once, where the
 * `max` of the civilization's `connections` leaves no room for another
 * beside it.
 */
export const Frame = z.strictObject({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The record, by its ID. */
  id: CivilizationId,
  /** The description, in place of the record's. */
  description: z.string().optional(),
  /** The address, in place of the record's: `host:port`, or a URL with a scheme of its own. Not checked here. */
  address: z.string().optional(),
});
export type Frame = z.infer<typeof Frame>;


/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 131;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
