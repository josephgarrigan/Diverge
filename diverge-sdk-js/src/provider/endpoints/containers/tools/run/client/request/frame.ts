// What a client's request frame carries for a tool container run.

import { DecodeError, valueOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Container } from "../../../../../../../shared/containers/request/container.js";

/**
 * Ask a provider to create a tool container.
 *
 * A `Container` and nothing else: the image, the limits, the arguments. What
 * makes it a tool container rather than the other kind is not in the request —
 * it is the image, and it is what the caller does on the channels once it runs:
 * the five MCP exchanges in `shared.mcp`, into the server the container runs.
 */
export const Frame = Container;
export type Frame = Container;

/**
 * This frame's tag among the scope-opening requests: one byte at the
 * front of the payload, which is what tells a reader which request it
 * holds. See the table in `provider.endpoints` for the whole
 * allocation.
 */
const TAG = 1;

/**
 * The tag, then the container as JSON — matching `images.read` rather than the
 * postcard the image Store's requests use: one of these is sent per container,
 * and the arguments are a JSON value, which cannot come back out of postcard at
 * all.
 */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}

/** The request out of its payload: an empty one, a tag naming some other request, or a body that does not parse is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (tag !== TAG) {
    throw new DecodeError("unexpected_tag", tag);
  }
  try {
    return Container.parse(valueOf(rest));
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
}
