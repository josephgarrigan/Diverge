// Watching an agent's container whole.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";

/**
 * Ask the civilization for an agent's container's tree, and every change to it
 * for as long as the scope is open: the container's whole filesystem. There is
 * no path to narrow it, since a watch is of the whole container. A container
 * that is not running is started for the watch — with every tool the agent is
 * served, any one of which failing to deploy fails the start and the request
 * with it — and held up while the scope is open.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The agent: by name, or by template and index. */
  agent: Agent,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 76;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
