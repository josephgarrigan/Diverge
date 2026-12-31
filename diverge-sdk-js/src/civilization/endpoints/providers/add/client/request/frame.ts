// A providers add request.

import { z } from "zod";
import { json, tagged, skipEmpty } from "../../../../../../wire/encode.js";
import { Direction } from "../../../direction.js";
import { Identity } from "../../../../../../shared/identity.js";
import { Relay } from "../../../../../../shared/relay.js";

/**
 * Ask the civilization to keep a provider's record, and to work with it from
 * now on: dial it when it is outgoing, admit it when it is incoming.
 */
export const Frame = z.intersection(
  z.intersection(
    z.object({
      /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
      justification: z.string().optional(),
      /** Served by another civilization: see `Relay`. Absent, served here. */
      relay: Relay.optional(),
      /** The provider, by the identity its token establishes. */
      identity: Identity,
    }),
    Direction,
  ),
  z.object({
    /** Whether the civilization works with it from now on. Absent, `true`. */
    enabled: z.boolean().optional(),
    /** What it is, in the caller's words: the operator's note, which the provider never sees. Absent, none. */
    description: z.string().optional(),
    /** The tags to put on it. Absent, none. */
    tags: skipEmpty(z.array(z.string())),
  }),
);
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 136;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
