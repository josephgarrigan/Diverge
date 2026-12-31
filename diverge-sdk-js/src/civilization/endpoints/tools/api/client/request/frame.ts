// One HTTP request to a tool's API.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../civilization/reference/tool.js";
import { Head } from "../../../../../../shared/containers/api/request/head.js";
import { headed } from "../../../../../../shared/containers/frontend/request/head.js";

/**
 * One HTTP request to a tool's API: the tool, then the head's
 * own members — `method`, `path`, `headers` — as
 * `shared.containers.api.request.Head` states them. Whoever asks — an
 * account, an agent's container or a tool's —
 * the program is told who, in the request's `diverge.network`
 * header: the `Caller` as the civilization attests it, set in place of any
 * the request carried.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** Whose API. */
  tool: Tool,
  ...Head.shape,
}).overwrite(headed);
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 174;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
