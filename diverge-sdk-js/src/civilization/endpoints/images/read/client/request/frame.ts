// Asking the civilization for an image's bytes.

import { z } from "zod";
import { json, tagged, skipEmpty } from "../../../../../../wire/encode.js";
import { Identity } from "../../../../../../shared/identity.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Image } from "../../../../../../shared/containers/request/image.js";

/**
 * Open a read scope on the civilization: the question whether it can supply
 * the ONE image this request names, and, where it can, a scope to ask
 * on channels for that image's manifests, blobs and proof.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The image: its digest, and the references its bytes may be fetched under. */
  image: Image,
  /**
   * The platforms wanted of the image: one or more, each once, each a
   * platform string such as `linux/amd64`. The civilization looks until it
   * has found a source for every one, and reports no platform that is
   * not among them. Absent, any platform will do: the first source
   * that can supply anything of the image ends the looking.
   */
  platforms: z.array(z.string()).min(1).optional(),
  /**
   * The remote civilizations the civilization does not ask, by the identities they
   * answer as. A civilization asking another sends every identity it was
   * itself told to ignore, and its own. Absent, none.
   */
  ignore: skipEmpty(z.array(Identity)),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 145;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
