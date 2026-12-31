// A civilizations add request.

import { z } from "zod";
import { json, tagged, skipEmpty } from "../../../../../../wire/encode.js";
import { Identity } from "../../../../../../shared/identity.js";
import { Relay } from "../../../../../../shared/relay.js";

/**
 * Ask the civilization to record a remote civilization, the account of ours it is
 * reached as, and the address it is dialled at. The record's ID is
 * the hash of the two identities — see `CivilizationId` — and the answer
 * carries it. A record of that ID already there is answered with it
 * and left as it is, its address with it: an address is changed by an
 * edit. The civilization dials the address from the moment the record is
 * kept, and keeps connections to it open for whatever uses the
 * record: the answer waits for none.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** What it is, in the caller's words. Absent, none. */
  description: z.string().optional(),
  /** The remote civilization, by the identity it answers a handshake as. */
  civilization: Identity,
  /** The identity this civilization presents to it, one of the host's, from whatever issuer: it need not be the remote's. */
  identity: Identity,
  /** Where the remote is dialled: `host:port`, or a URL with a scheme of its own. Required, and not checked here: see the rules of `civilization.endpoints.civilizations`. */
  address: z.string(),
  /** The tags to put on it. Absent, none. */
  tags: skipEmpty(z.array(z.string())),
});
export type Frame = z.infer<typeof Frame>;


/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 130;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
