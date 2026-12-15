// Copying a file or a directory out of a tool's container to a destination.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../daemon/reference/tool.js";
import { Destination } from "../../../../../../daemon/transfer/destination.js";

/**
 * Ask the daemon to copy a file or a directory out of a
 * tool's container to a destination: see
 * `daemon.transfer.Destination` for what lands where. The bytes
 * never reach the client: the daemon copies on its own connections.
 * A source whose container is not running is deployed for the
 * operation, and held up while it is read; a tool that mounts its
 * agent's files brings its agent's container up with it, and such a tool its
 * agent then has no longer is `not_found`. An agent or a
 * tool the destination names that is not running is
 * started for the operation and held up until it finishes, when its idle time begins.
 */
export const Frame = z.object({
  /** The tool: its template by id, and whose it is. */
  tool: Tool,
  /** The file or directory, as components from the container's root: empty, the whole root. Each component a name: not empty, not `.` or `..`, holding no `/` and no NUL. */
  path: z.array(z.string()),
  /** Where it lands. */
  to: Destination,
  /** Served by another daemon: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 97;

/** The payload: the tag, then the frame as JSON, as every request of the daemon's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
