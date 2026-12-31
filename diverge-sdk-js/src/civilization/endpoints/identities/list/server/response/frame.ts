// An identities list's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { Identity } from "./identity.js";

/** The identities, by issuer then subject, each with its tags; unauthorized; or a failure. Exactly one, then the finish. */
export const Frame = z.union([
  /** Every identity the filter lets through. Tag `0`. */
  z.strictObject({ listed: z.array(Identity) }),
  /** The authorizer refused the request; nothing changed. Tag `1`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `3`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `4`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure: the identities could not be read. See `shared.error.Error` for why it says so little. Tag `2`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const LISTED = 0;
const UNAUTHORIZED = 1;
const UNAUTHORIZED_WITH_ERROR = 3;
const UNAUTHORIZED_WITH_MESSAGE = 4;
const ERROR = 2;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised. A tag that names no variant
 * is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case LISTED:
      return { listed: z.array(Identity).parse(jsonOf(rest)) };
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
