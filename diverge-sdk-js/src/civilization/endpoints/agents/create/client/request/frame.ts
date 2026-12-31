// Creating an agent from a template.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Inner } from "../../../../../../civilization/create/inner.js";

/**
 * Ask the civilization to make an agent: from a template by its id, under
 * a name if one is given — `create.Inner`, flattened, and the name. Its
 * template lists the tools it always has, and an `attach` gives it more:
 * no tool is named here. The agent has every tool its template lists from
 * the create, which finds or makes each: where one may not be made,
 * nothing is, the agent neither, and the answer is the error, naming its
 * tool template. Nothing runs, but for an eager agent and an eager tool:
 * the container is work made from the record on
 * its first message. A name is unique among the
 * caller's agents, else `in_use`; a nameless agent is reached by
 * template and index.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  ...Inner.shape,
  /** The name, if the agent is to have one; unique among the caller's agents. Absent, none. */
  name: z.string().optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 0;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
