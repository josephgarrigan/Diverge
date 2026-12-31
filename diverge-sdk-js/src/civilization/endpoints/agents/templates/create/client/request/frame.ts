// Creating an agent template.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { Template } from "../../../../../../../civilization/endpoints/agents/templates/template.js";

/**
 * Ask the civilization to keep an agent template: the template itself,
 * flattened — `{"type":"agent"}` among its members, the image, the limits,
 * the arguments — whose id is its hash, so a template made twice is the one
 * template, answered `exists` with the id the caller already has. No name:
 * the id is the name.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  ...Template.shape,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 9;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
