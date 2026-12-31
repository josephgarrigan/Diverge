// What a `call tool` answers.

import { z } from "zod";
import { CallToolResultSchema } from "../../rmcp.js";
import { DecodeError, over, splitTag, valueOf } from "../../../../wire/decode.js";
import { json, tagged } from "../../../../wire/encode.js";
import { ErrorData } from "../../error_data.js";

/**
 * What answers a `tools/call`: the result, or the server's error.
 * Exactly one, then the channel's finish. A payload leads with one
 * byte saying which — `0` for `result`, `1` for `error` — and the
 * rest is that variant's JSON. A tool that failed in its own terms
 * is a `result` with `isError`; an `error` is the server's.
 */
export type Frame = { readonly result: z.infer<typeof CallToolResultSchema> } | { readonly error: ErrorData } | "too_large";
// Annotated rather than inferred: MCP's result types name a `JSONValue`
// the package does not export, which a declaration could not refer to.
export const Frame: z.ZodType<Frame> = z.union([
  /** The server's answer. Tag `0`. */
  z.strictObject({ result: CallToolResultSchema }),
  /** The server's error, whole. Tag `1`. */
  z.strictObject({ error: ErrorData }),
  /**
   * What there was to answer with, a result or an error, is over
   * `MAX_VALUE_SIZE`, and is not sent. Whoever reads it answers an MCP
   * error for it: see `shared.mcp.tooLarge`. Tag `2`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);

const RESULT = 0;
const ERROR = 1;
const TOO_LARGE = 2;

/**
 * A frame's payload: the tag byte, then the variant's own JSON — what
 * a side answering the ask writes.
 */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  return "result" in frame ? tagged(RESULT, json(CallToolResultSchema, frame.result)) : tagged(ERROR, json(ErrorData, frame.error));
}

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed by MCP's schema. A tag that names no variant is the
 * `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case RESULT:
      return { result: CallToolResultSchema.parse(valueOf(rest)) };
    case ERROR:
      return { error: ErrorData.parse(valueOf(rest)) };
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
