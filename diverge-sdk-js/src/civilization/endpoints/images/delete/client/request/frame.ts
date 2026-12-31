// Deleting one image in a Store of the civilization's, or some of its platforms.

import { z } from "zod";
import { json, tagged, skipEmpty } from "../../../../../../wire/encode.js";
import { Identity } from "../../../../../agent_log/identity.js";
import { Relay } from "../../../../../../shared/relay.js";

/**
 * Ask the civilization to delete one image in its Store on a provider, or
 * some of its platforms: the provider and the digest name the image,
 * as `list` answers them. The civilization asks the provider as itself, so
 * what is deleted is the civilization's own image there.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The provider whose Store of the civilization's the image is deleted from. */
  provider: Identity,
  /** The image's manifest digest, `<algorithm>:<hex>`. */
  digest: z.string(),
  /**
   * The platforms to delete of it: each once, each a platform string
   * such as `linux/amd64`. Absent or empty, the whole image. Every one
   * must be a platform the civilization holds of the image there, or the
   * delete is `platform_not_held` and nothing is deleted. Naming every
   * platform held deletes the image. The digest is the image still
   * where some stay.
   */
  platforms: skipEmpty(z.array(z.string())),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 163;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
