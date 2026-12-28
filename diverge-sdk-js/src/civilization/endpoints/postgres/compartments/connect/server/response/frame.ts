// A connect's answers: what the database says, or why there is no
// connection.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { Error } from "../../../../../../../shared/error.js";
import { base64 } from "../../../../../../../shared/containers/exec/response/base64.js";

/**
 * One answer on a connection, as JSON writes it: bytes the database
 * said, in standard base64, or the one answer that says why there is
 * no connection. What the stream yields is the `Item`, the same frame
 * with the bytes. The rules:
 *
 * 1. `bytes` comes zero or more times, in the order the database
 *    said them, and the finish follows the last: the session over,
 *    by either end. Where they are cut means nothing.
 * 2. `not_found`, `forbidden` and `error` each come alone, with
 *    nothing before them, and the finish follows: no connection was
 *    made.
 * 3. What fails once the connection is admitted is in the bytes, as
 *    Postgres's own `ErrorResponse`.
 */
export const Frame = z.union([
  /** Bytes of the backend protocol, as the database said them. Tag `0`. */
  z.strictObject({ bytes: z.base64() }),
  /** What the compartment would be of is not there, and it is on no record. Tag `1`. */
  z.literal("not_found"),
  /** The account the request is served for holds no grant allowing it. Tag `2`. */
  z.literal("forbidden"),
  /** A failure before anything was dialled. Tag `3`. */
  z.strictObject({ error: Error }),
]);
export type Frame = z.infer<typeof Frame>;

/** One answer as the stream yields it: the frame with the database's bytes. */
export type Item = { readonly bytes: Uint8Array } | "not_found" | "forbidden" | { readonly error: Error };

const BYTES = 0;
const NOT_FOUND = 1;
const FORBIDDEN = 2;
const ERROR = 3;

/**
 * An item out of its payload: the tag byte, then the bytes as they
 * are, nothing for a bare answer, the error's JSON for a failure. The
 * bytes are a view of the payload, never copied. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Item {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case BYTES:
      return { bytes: rest };
    case NOT_FOUND:
      return "not_found";
    case FORBIDDEN:
      return "forbidden";
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}

/** An item as JSON writes it: the bytes in base64. */
export function json(item: Item): Frame {
  if (typeof item === "object" && "bytes" in item) {
    return { bytes: base64(item.bytes) };
  }
  return item;
}
