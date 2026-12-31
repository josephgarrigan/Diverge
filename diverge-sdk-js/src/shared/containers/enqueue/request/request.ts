// A batch of messages for the agent.

import { z } from "zod";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";
import { Item } from "./item.js";

/**
 * Send a batch of messages to the agent, or one structured decision.
 *
 * With no loop running, a chat batch starts one, and is its input.
 * With one running, the batch is QUEUED, not injected: the turn in
 * flight always runs to completion, and the agent picks the batch up
 * at a seam of its own choosing. Nothing about this interrupts
 * anything, ever. Each message is MCP's content blocks, in order; an
 * image that cannot take one refuses the whole batch in its own words.
 *
 * One frame answers, then the finish: `delivered` when the agent's
 * program has every message of it, an error when the agent refused it
 * or no run could start on it. Chat and decisions never share a run: a
 * decision starts a run of its own or is queued onto an open one a
 * decision started, where the program answers several at once if it
 * can, and either kind waits for a run of the other kind to end.
 *
 * The `index` orders requests a caller sends without waiting: numbered
 * per run scope from `0`, one more each, chat and decisions alike, and
 * the proxy hands the items over strictly in that order.
 */
export const Request = z.intersection(
  z.object({
    /** This request's place among the requests of its run scope: `0` for the first, one more for each after. */
    index: z.number().int().nonnegative(),
  }),
  Item,
);
export type Request = z.infer<typeof Request>;

/** Its JSON, and nothing in front of it: the tag belongs to whichever frame carries it. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** The request out of its JSON. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
