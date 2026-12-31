// A create's answer: what becomes of the request.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { Created } from "./created.js";
import { Responded } from "./responded.js";

/**
 * What becomes of a request, or the one refusal that ends the create.
 * `created`, first; then `responded` and the finish — or, where the
 * caller took the request back or went, the finish with no `responded`
 * before it. A create that is refused is exactly one of `unauthorized`,
 * `no_recipient` and `error`, with nothing before it, then the finish.
 */
export const Frame = z.union([
  /** The request exists. Tag `0`. */
  z.strictObject({ created: Created }),
  /** It was answered. Tag `2`; tag `1` is retired, and once said that a listener was sent it. */
  z.strictObject({ responded: Responded }),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `1`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** The request is made of nobody: no account, no agent and no tool there is is one the request addresses. Tag `4`. */
  z.literal("no_recipient"),
  /** A failure. Tag `5`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare answer.
 * A tag that names no variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case 0:
      return { created: Created.parse(jsonOf(rest)) };
    case 2:
      return { responded: Responded.parse(jsonOf(rest)) };
    case 3:
      return "unauthorized";
    case 4:
      return "no_recipient";
    case 5:
      return { error: Error.parse(jsonOf(rest)) };
    case 1:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case 6:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
