// A daemons delete request.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { DaemonId } from "../../../id.js";

/** Ask the daemon to delete a record, by its ID. Refused while something names it as the daemon it is on — a tool of that daemon's an agent lists, or a FUSE mount of a volume there, an agent's or a template's: those are taken first. */
export const Frame = z.object({
  /** The record, by its ID. */
  id: DaemonId,
  /** Served by another daemon: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;


/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 132;

/** The payload: the tag, then the frame as JSON, as every request of the daemon's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
