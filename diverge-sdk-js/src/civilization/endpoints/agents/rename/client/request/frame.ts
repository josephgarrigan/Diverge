// Renaming an agent: giving it a name, or leaving it with none.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";

/**
 * Ask the civilization to name an agent, or to leave it with no name,
 * whatever the agent is doing.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The agent: by name, or by template and index. */
  agent: Agent,
  /** The name it is to have, unique among the civilization's agents: another's is `in_use`. `null` or absent, the agent has no name from then on. The name it has already changes nothing. */
  name: z.string().nullable().optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 6;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
