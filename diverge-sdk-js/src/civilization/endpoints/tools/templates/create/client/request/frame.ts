// Creating a tool template.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { Template } from "../../../../../../../shared/containers/dependencies/template.js";

/**
 * Ask the civilization to make a template.
 *
 * The template and nothing else: there is no name to choose, since
 * the template's id is its hash. The civilization answers the id whether
 * the template is new or was made before — by a create, or by an
 * agent's program declaring it at its registration — so a caller
 * that creates the same template twice holds one. The template is
 * whole and flat: its members are the request's.
 */
export const Frame = z.object({
  ...Template.shape,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 25;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
