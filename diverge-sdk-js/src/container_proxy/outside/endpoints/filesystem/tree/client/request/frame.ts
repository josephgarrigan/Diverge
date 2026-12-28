// What a client's request frame carries for a tree.

import { z } from "zod";
import * as tagged_json from "../../../../tagged_json.js";

/**
 * Watch the container's tree. `/proc`, `/sys` and `/dev` are the
 * proxy's own to leave out and are never in it.
 */
export const Frame = z.object({});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: see the table in `outside.endpoints`. */
const TAG = 3;

/** The tag, then the frame as JSON. */
export function encode(frame: Frame): Uint8Array {
  return tagged_json.encode(TAG, Frame, frame);
}

/** The frame out of its payload, its tag checked. */
export function decode(bytes: Uint8Array): Frame {
  return tagged_json.decode(TAG, Frame, bytes);
}
