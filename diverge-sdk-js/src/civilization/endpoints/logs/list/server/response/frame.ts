// A log's answer: a stream.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../wire/decode.js";
import { Error } from "../../../../../../shared/error.js";
import { Entry } from "../../../entry.js";

/**
 * A log's answer: one item, the mark that the read is live,
 * unauthorized, or a failure. Zero or more items, each in log order,
 * then the finish — after the client's cancel, the count met, the
 * span exhausted, or the subject's deletion; or exactly one `error`,
 * last; or the scope is exactly one `unauthorized`. A request that
 * watches is answered with exactly one `watch` once the log as it
 * stood is sent, unless the watch ends with the history; a request
 * that does not watch never sees one. A finish with nothing before it
 * is a log in which nothing matched. Not a listing: nothing is ever
 * removed. An error is the one item that changes once kept: the same
 * error kept again, with nothing between, is counted on it (see the
 * agent log's `Error`). A request that watches is sent such an item
 * again, whole, under the same `logs_index`, each time it is counted,
 * before any item kept after it: a client keeps the later in the
 * earlier's place. An item sent again counts toward no `count`.
 */
export const Frame = z.union([
  /** One item of the log, with its place and its time. Tag `0`. */
  z.strictObject({ item: Entry }),
  /** The authorizer refused the request; nothing changed. Tag `1`. */
  z.literal("unauthorized"),
  /** The authorizer gave no answer, so the request was not let through; nothing changed. The error says why. Tag `4`. */
  z.strictObject({ unauthorized_with_error: Error }),
  /** The authorizer refused the request, and says more; nothing changed. Its message, as it wrote it. Tag `5`. */
  z.strictObject({ unauthorized_with_message: z.string() }),
  /** A failure. See `shared.error.Error` for why it says so little. Tag `2`. */
  z.strictObject({ error: Error }),
  /** The history is sent and the read is live: what follows lands as it is sent. Tag `3`. */
  z.literal("watch"),
]);
export type Frame = z.infer<typeof Frame>;

const ITEM = 0;
const UNAUTHORIZED = 1;
const UNAUTHORIZED_WITH_ERROR = 4;
const UNAUTHORIZED_WITH_MESSAGE = 5;
const ERROR = 2;
const WATCH = 3;

/**
 * A frame out of its payload: the tag byte, then the variant's own
 * JSON, parsed as what the tag promised — nothing for a bare
 * answer, the error's value for a failure. A tag that names no
 * variant is the `unexpected_tag` error.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case ITEM:
      return { item: Entry.parse(jsonOf(rest)) };
    case UNAUTHORIZED:
      return "unauthorized";
    case UNAUTHORIZED_WITH_ERROR:
      return { unauthorized_with_error: Error.parse(jsonOf(rest)) };
    case UNAUTHORIZED_WITH_MESSAGE:
      return { unauthorized_with_message: z.string().parse(jsonOf(rest)) };
    case ERROR:
      return { error: Error.parse(jsonOf(rest)) };
    case WATCH:
      return "watch";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
