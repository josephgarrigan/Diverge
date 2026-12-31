// Signing an identity in at the civilization.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";

/**
 * Ask the civilization to sign an identity in, kept in its database, by the
 * device authorization grant.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The issuer, exactly as its discovery document names it. */
  issuer: z.string(),
  /** The subject to sign in as: the `sub` the approval must name. */
  subject: z.string(),
  /** The public client the civilization signs in as at the issuer. */
  client_id: z.string(),
  /** The scope asked for, space-separated; `openid` and `offline_access` are added where it lacks them. Absent, those two alone. */
  scope: z.string().optional(),
  /** What the access token is for, RFC 8707's `resource`. Absent, the issuer's own choice. */
  resource: z.string().optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 128;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
