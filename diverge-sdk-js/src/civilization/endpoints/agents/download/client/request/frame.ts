// Downloading a file or a directory out of an agent's container.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";

/**
 * Ask the civilization to send a file or a directory out of an agent's
 * container. What comes back is addressed relative to the path
 * named: a file's chunks carry the empty path, a directory's each
 * file's path within it — see `civilization.download.Chunk`. A container
 * that is not running is started for the operation — with every tool the agent is served, any one of which failing to deploy fails the start and the operation with it —
 * and held up until it finishes, when its idle time begins.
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
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 59;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
