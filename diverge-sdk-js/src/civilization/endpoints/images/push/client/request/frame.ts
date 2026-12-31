// Asking the civilization to push an image into its Store on a provider.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Identity } from "../../../../../agent_log/identity.js";
import { Image } from "../../../../../../shared/containers/request/image.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Source } from "./source.js";

/**
 * Ask the civilization to push an image into its Store on a provider: the
 * provider's `images.push`, asked by the civilization as itself.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The provider to push to, and whose Store of the civilization's the image goes into. */
  provider: Identity,
  /**
   * The image: its digest, which is the image, and the references
   * under which its bytes may be fetched. A reference naming a
   * registry the provider uses lets the provider fetch it there; with
   * none that does, the source is asked for it.
   */
  image: Image,
  /** Who is asked for the image where the provider asks: the client, one provider, or one remote civilization. Required. */
  source: Source,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  /** The platforms to hold of the image; every one must be a platform the image has: one or more, each once, each `os/architecture` such as `linux/amd64`. Required. */
  platforms: z.array(z.string()).min(1),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 160;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
