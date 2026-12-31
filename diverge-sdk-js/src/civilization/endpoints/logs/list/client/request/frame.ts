// Reading a log: an agent's or a tool's, the subject named.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { json, tagged } from "../../../../../../wire/encode.js";
import { Relay } from "../../../../../../shared/relay.js";
import { Subject } from "../../../subject.js";
import { Types } from "./types.js";

/**
 * Ask the civilization for a log — an agent's or a tool's, the subject named: every item kept, narrowed by
 * where in the log, when, and what kind, the first `count` of them,
 * and then, with `watch`, every item as it is kept — historical then
 * live, with no marker between, an item at the seam sent exactly
 * once. A watch ends on its own when `count` is met, when the log
 * holds an item at or past `logs_index_to`, or when one is kept
 * later than `created_to` or the civilization's clock passes it; with none
 * of those, never. Spans are inclusive at both ends.
 *
 * `last` begins the read at the last items of the log: the `last`-th
 * item the filter lets through, counted from the newest backwards as
 * the log stands, or from `logs_index_to` where that is given. What it
 * begins at is still sent oldest first. A filter that lets through
 * fewer begins at the first of them, so fewer than `last` items coming
 * back, with `logs_index_to` given, says the start of the log was
 * reached. A watch goes on from there, an item that lands while the
 * civilization counts back sent after the history. `0` sends no history.
 */
const Head = z.object({
  /** The justification for running this command: why it is being run, in the caller's words. Mostly for the caller's authorizer to read: see `civilization.authorizer`. Absent, none given. */
  justification: z.string().optional(),
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
  /** Whose log: an agent's or a tool's, or an account's commands. */
  of: Subject,
  /** The first `logs_index` to read, inclusive; absent, the log's first. */
  logs_index_from: z.number().int().nonnegative().optional(),
  /** The last `logs_index` to read, inclusive; absent, the log's last — and, watching, no last at all. */
  logs_index_to: z.number().int().nonnegative().optional(),
  /** The earliest `created` to read, inclusive; absent, the log's first. */
  created_from: UtcDateTime.optional(),
  /** The latest `created` to read, inclusive; absent, the log's last — and, watching, no last at all. */
  created_to: UtcDateTime.optional(),
});

/** The members after `Types`, where the Rust declares them. */
const Tail = z.object({
  /** Begin at the last this-many items the filter lets through, counted from the newest. Absent, the read begins at the first the spans hold. */
  last: z.number().int().nonnegative().optional(),
  /** How many items to send at most, counting what comes back and not what the filter reads; once that many have been sent the scope finishes, whether or not more would have matched. `0` sends nothing and finishes at once. Absent, no cap. */
  count: z.number().int().nonnegative().optional(),
  /** Whether to watch: `true`, the civilization sends what matches now and then runs the filter over each item as it lands, until the count is met, the filter can never match again, a cancel, or the subject's deletion; `false` or absent, the civilization sends what matches now and finishes. */
  watch: z.boolean().optional(),
});

/**
 * The request: its members, and among them, where the Rust flattens
 * `Types` — after `created_to` — `include` or `exclude`:
 * which kinds of item, by their `type`: those listed, or every one but
 * those listed. See `Types`. Neither, every kind; both, no request.
 */
export const Frame = z.intersection(z.intersection(Head, Types), Tail);
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 114;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
