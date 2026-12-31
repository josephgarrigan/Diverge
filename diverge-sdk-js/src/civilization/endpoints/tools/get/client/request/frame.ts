// Getting one tool.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Tool } from "../../../../../../civilization/reference/tool.js";

/**
 * Ask the civilization for one tool: see `reference.Tool`, the template by
 * id and whose it is. The request states whether the template's
 * arguments are to be shown. A template that is none, and an owner
 * the template has no tool under, are each `not_found`.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The tool: its template by id, and whose it is. */
  tool: Tool,
  /** Whether the answer carries the template's arguments. Required, `true` or `false`, and never supposed. `true`, the template in the answer has its `arguments`; `false`, it has none. Either is judged by the `get` alone. */
  arguments: z.boolean(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 90;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
