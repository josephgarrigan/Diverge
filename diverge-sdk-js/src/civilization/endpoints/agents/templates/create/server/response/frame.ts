// A create's answer.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";

/** What follows the `ToolTemplateNotFound` tag, as JSON. */
const ToolTemplateNotFound = z.object({
  /** Those the civilization does not have, by id, in the order listed: at least one. */
  templates: z.array(z.string()),
});

/**
 * A create's answer: the template is kept, under its id; it was kept
 * already, under that same id; what it names is not there; unauthorized;
 * or a failure. The two
 * first carry the id as a JSON string after the tag.
 */
export const Frame = z.union([
  /** The template is kept: its id, the hash of it. Tag `0`. */
  z.strictObject({ created: z.string() }),
  /** The template was kept already, by anyone: its id, the one the caller already has. Tag `1`. */
  z.strictObject({ exists: z.string() }),
  /** The authorizer refused the request; nothing changed. Tag `2`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `6`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** The authorizer names a tool template, or a tool of an agent's, the civilization does not have; nothing was created. Tag `5`. */
  z.literal("authorizer_not_found"),
  /** The template's `tools` name tool templates the civilization does not have; nothing was made. Tag `7`, then `{"templates":[…]}`. */
  z.strictObject({ tool_template_not_found: ToolTemplateNotFound }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

const CREATED = 0;
const EXISTS = 1;
const UNAUTHORIZED = 2;
const UNAUTHORIZED_WITH_ERROR = 4;
const UNAUTHORIZED_WITH_MESSAGE = 6;
const ERROR = 3;
const AUTHORIZER_NOT_FOUND = 5;
const TOOL_TEMPLATE_NOT_FOUND = 7;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case CREATED:
      return { created: z.string().parse(jsonOf(rest)) };
    case EXISTS:
      return { exists: z.string().parse(jsonOf(rest)) };
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case AUTHORIZER_NOT_FOUND:
      return "authorizer_not_found";
    case TOOL_TEMPLATE_NOT_FOUND:
      return { tool_template_not_found: ToolTemplateNotFound.parse(jsonOf(rest)) };
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
