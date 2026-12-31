// A civilizations add's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { CivilizationId } from "../../../id.js";

/** Exactly one per scope, before the finish. */
export const Frame = z.union([
  /** The record is kept, by this ID. Tag `0`. */
  z.strictObject({ added: CivilizationId }),
  /** A record of this ID — the same remote, as the same account — is kept already; nothing changed, its address among it. Tag `1`. */
  z.strictObject({ exists: CivilizationId }),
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

/** A frame out of its payload: the tag byte, then the ID's JSON for the first two, the error's for a failure. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case 0:
      return { added: CivilizationId.parse(jsonOf(rest)) };
    case 1:
      return { exists: CivilizationId.parse(jsonOf(rest)) };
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
