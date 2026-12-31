// What a client's request frame carries for an agent container run.

import type { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Container } from "../../../../../../../shared/containers/request/container.js";

/**
 * Ask a provider to create an agent container.
 *
 * A `Container` and nothing else: the image, the limits, the arguments. What
 * makes it an agent container rather than the other kind is not in the request
 * — it is the image, and it is what the caller does on the channels once it
 * runs: a message for the agent, and its conversation on the scope's own main
 * stream.
 */
export const Frame = Container;
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 0;

/** The payload: the tag, then the container as JSON. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}

/** The frame out of its payload: a tag other than this request's is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  return Frame.parse(valueOf(rest));
}
