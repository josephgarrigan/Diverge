// Running one command in an agent's container.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";
import { Request } from "../../../../../../shared/containers/exec/request/request.js";

/**
 * Run one command in an agent's container, its output streamed: the
 * agent, then the command's own members — `argv`, `cwd`, `env` —
 * as `shared.containers.exec.request.Request` states them.
 */
export const Frame = z.object({
  /** Whose container. */
  agent: Agent,
  ...Request.shape,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 115;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
