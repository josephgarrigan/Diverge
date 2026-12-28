// Whom a message request is for, read without the rest of it.

import { z } from "zod";
import { jsonOf } from "../../../../../../wire/decode.js";
import { Agent } from "../../../../../../civilization/reference/agent.js";
import { Relay } from "../../../../../../shared/relay.js";
import { TAG } from "./frame.js";

/**
 * The two members of a message request that say whom it is for and
 * where it is served, read off the request's payload with everything
 * else in it skipped. What a civilization reads as a request arrives, to
 * give the message its place in the order it came in — see "The
 * order" in `agents.message` — before anything is made of its
 * content, which may be large. The rules:
 *
 * 1. **The same members, read the same way** as the `Frame` reads
 *    them, so a payload this does not read is one the frame does not
 *    read either.
 * 2. **Nothing else is kept.** The message, its content and `watch`
 *    are passed over, not parsed.
 */
export const Addressee = z.object({
  /** The agent, as the request names it. */
  agent: Agent,
  /** The civilizations the request is relayed along, when it names any. */
  relay: Relay.optional(),
});
export type Addressee = z.infer<typeof Addressee>;

/**
 * Whom the message request in `payload` is for: `null` for a payload
 * that is no message request, or that does not read.
 */
export function peek(payload: Uint8Array): Addressee | null {
  if (payload[0] !== TAG) {
    return null;
  }
  let value: unknown;
  try {
    value = jsonOf(payload.subarray(1));
  } catch {
    return null;
  }
  const read = Addressee.safeParse(value);
  return read.success ? read.data : null;
}
