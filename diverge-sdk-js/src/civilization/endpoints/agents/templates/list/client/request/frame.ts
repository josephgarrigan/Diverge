// Listing the agent templates, narrowed, and keeping the list.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { Filter } from "./filter.js";

/**
 * Ask the civilization for the agent templates, narrowed. Everything but `arguments` is optional, and a
 * request with nothing else — `{"arguments":false}` on the wire — is
 * every one there is, each template without its
 * arguments. The members but `arguments` and `count` are the filter,
 * flattened in.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  ...Filter.shape,
  /** Whether the list carries each template's arguments. Required, `true` or `false`, and never supposed, so `{}` is no request. `true`, every template the list sends has its `arguments`; `false`, none has. Either is judged by the `list` alone. */
  arguments: z.boolean(),
  /** How many the list is kept to: the first that many that match. `0` is a list of nothing. Absent, no cap. */
  count: z.number().int().nonnegative().optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 11;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
