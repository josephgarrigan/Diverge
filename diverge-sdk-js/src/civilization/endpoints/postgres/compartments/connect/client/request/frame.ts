// Opening one Postgres connection into a compartment.

import { z } from "zod";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Relay } from "../../../../../../../shared/relay.js";
import { Compartment } from "../../../compartment.js";

/**
 * Ask the civilization for one Postgres connection into a compartment, made
 * if it is not there yet. The rules, in order:
 *
 * 1. `forbidden` with no `connect` grant at all.
 * 2. A compartment on record is reached as it is — one whose agent,
 *    tool or template is gone among them, for as long as it is on
 *    record. `forbidden` where the grants do not reach it.
 * 3. A compartment not on record is made by this connection, as
 *    `create` makes one: `not_found` where what it would be of is not
 *    there, `forbidden` where the grants do not reach what it would be.
 * 4. Else the connection, until either end closes. While it is open
 *    it is listed among the database's open connections, by who
 *    opened it, and a `delete` of the compartment answers `in_use`.
 *
 * What crosses is the PostgreSQL frontend and backend protocol,
 * version 3, unread and unframed: the client begins with a startup
 * packet (an `SSLRequest` or `GSSENCRequest` before it is answered
 * `N`); the database it names is not read; the civilization answers
 * `AuthenticationOk` itself, then relays every message either way. A
 * failure before the relay is Postgres's own `ErrorResponse`, in the
 * bytes, then the finish. A `CancelRequest` is a connect of its own.
 */
export const Frame = z.object({
  /** Which compartment. An agent is named by its name or by its template and index. */
  compartment: Compartment,
  /** Served by another civilization: see `Relay`. Absent, served here. */
  relay: Relay.optional(),
});
export type Frame = z.infer<typeof Frame>;

/** This frame's tag among the scope-opening requests: one byte at the front of the payload. */
const TAG = 176;

/** The payload: the tag, then the frame as JSON, as every request of the civilization's is. */
export function encode(frame: Frame): Uint8Array {
  return tagged(TAG, json(Frame, frame));
}
