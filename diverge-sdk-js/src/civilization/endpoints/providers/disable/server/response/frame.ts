// A providers disable's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";

/** Exactly one per scope, before the finish. */
export const Frame = z.union([
  /** The provider is disabled, whether or not it was. Tag `0`. */
  z.literal("done"),
  /** No record has the identity; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `5`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure; nothing changed. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** A frame out of its payload: the tag byte, and the error's JSON for a failure. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case 0:
      return "done";
    case 1:
      return "not_found";
    case 2:
      return "unauthorized";
    case 3:
      return { error: Error.parse(jsonOf(rest)) };
    case 4:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case 5:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
