// Why a command could not send, as the page reads it.

import { z } from "zod";
import type { SendError } from "../client/error.js";

/**
 * What a command rejects with: a `SendError` in the three kinds the
 * page's own send error has. `connection`: nothing will go out on this
 * connection — the socket is gone, the router is gone, nothing is
 * dialled, or the dial itself failed; the message says which. `scope`:
 * this end has no such scope open; the connection is fine and every
 * other scope on it is unaffected. `too_large`: the request is over
 * `MAX_VALUE_SIZE`, and nothing was sent. Serialized as
 * `{"kind": "connection" | "scope" | "too_large", "message": "..."}`, which is what
 * the proxy handle reads back into its `SendError`.
 */
export const Refusal = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("connection"), message: z.string() }),
  z.object({ kind: z.literal("scope"), message: z.string() }),
  z.object({ kind: z.literal("too_large"), message: z.string() }),
]);
export type Refusal = z.infer<typeof Refusal>;

/** A send's error as a refusal: a scope not open is `scope`; the connection or the router gone is `connection`. */
export function refusalOf(error: SendError): Refusal {
  return { kind: error.kind, message: error.message };
}
