// Asking an agent something.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Message } from "./message.js";

/**
 * Ask the civilization to ask an agent something: the agent, what is asked
 * — the `type` and that kind's members, beside the frame's own: see
 * `Message` — and whether to watch. The agent's container is started
 * for it if it does not run. Unwatched, the one answer comes when
 * the request's fate is known — handed to the agent's program, or
 * refused — which may be long after the ask; watched, the answer is
 * the items of the agent's log that are the request's. Nothing times
 * it out, and nothing takes the request back.
 */
export const Frame = z.intersection(
  z.intersection(
    z.object({
      /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
      justification: z.string().optional(),
      /** Served by another civilization: see `Relay`. Absent, served here. */
      relay: Relay.optional(),
      /**
       * The agent: one of this civilization's, by its name, as its create
       * gave it, or by its template and its index, which name it once
       * and for all. See `reference.Agent`.
       */
      agent: Agent,
    }),
    Message,
  ),
  z.object({
    /**
     * Whether to watch: `true` has the answer be the part of the
     * agent's log that is the request's, as the response states.
     * Absent or `false`, the answer is the request's fate alone.
     */
    watch: z.boolean().optional(),
  }),
);
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
export const TAG = 3;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
