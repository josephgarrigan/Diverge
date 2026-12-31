// Copying a file or a directory out of an agent's container to a destination.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";
import { Destination } from "../../../../../../civilization/transfer/destination.js";

/**
 * Ask the civilization to copy a file or a directory out of an agent's
 * container to a destination: see `civilization.transfer.Destination` for
 * what lands where. The bytes never reach the client: the civilization
 * copies on its own connections. A container at either end that is
 * not running is started for the operation and held up until it
 * finishes, when its idle time begins — an agent's with every tool the agent is served, any one
 * of which failing to deploy fails the start and the request with it. An agent or a tool the
 * destination names that is not running is started and held the same
 * way.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The agent: by name, or by template and index. */
  agent: Agent,
  /** The file or directory, as components from the container's root: empty, the whole root. Each component a name: not empty, not `.` or `..`, holding no `/` and no NUL. */
  path: z.array(z.string()),
  /** Where it lands. */
  to: Destination,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 61;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
