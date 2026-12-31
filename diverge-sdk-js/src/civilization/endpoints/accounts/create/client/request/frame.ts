// Creating an account: an identity, with what it is for and its authorizer.

import { z } from "zod";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Identity } from "../../../../../../shared/identity.js";
import { Authorizer } from "../../../../../authorizer/authorizer.js";
import { Relay } from "../../../../../../shared/relay.js";

/**
 * Ask the civilization to create an account: an identity it admits from
 * now on, with what it is for beside and what authorizes its requests.
 * An identity that is an account's already is refused; so is an
 * authorizer the civilization does not have.
 */
export const Frame = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** The identity the account is: the `(issuer, subject)` a client's token must establish to be served as it. */
  identity: Identity,
  /** What the account is for, in words of the caller's; compared by nobody and read by people. Absent, none. */
  description: z.string().optional(),
  /** What authorizes every request the account puts to the civilization: see `authorizer`. Required. */
  authorizer: Authorizer,
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 45;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
