// A delete's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A delete's answer: the template is gone, no template is the one
 * named, a tool is made from it or an agent template lists it, unauthorized, or a failure.
 *
 * `NotFound` and `InUse` are ANSWERS: the civilization looked, and either
 * no template of the caller's has the id, or one does and a tool is
 * made from it or an agent template lists it, and in either case nothing
 * was deleted and nothing is retried — the caller has the wrong id, or
 * asks again once every tool made from the template, and every agent
 * template that lists it, is deleted. An `Error` is the absence of an answer:
 * the civilization could not delete the template, for whatever reason it
 * knows, and the template is as it was.
 */
export const Frame = z.union([
  /** The template is gone. Tag `0`. */
  z.literal("deleted"),
  /** No template is the one named; nothing changed. Tag `1`. */
  z.literal("not_found"),
  /** A tool is made from the template, or an agent template lists it, and it was left as it is; nothing was deleted. Tag `2`. */
  z.literal("in_use"),
  /** The authorizer refused the request; nothing changed. Tag `3`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `5`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `4`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const DELETED = 0;
const NOT_FOUND = 1;
const IN_USE = 2;
const UNAUTHORIZED = 3;
const UNAUTHORIZED_WITH_ERROR = 5;
const UNAUTHORIZED_WITH_MESSAGE = 6;
const ERROR = 4;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DELETED:
      return "deleted";
    case NOT_FOUND:
      return "not_found";
    case IN_USE:
      return "in_use";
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
