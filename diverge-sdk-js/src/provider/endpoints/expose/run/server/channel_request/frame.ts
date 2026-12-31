// What a server's channel request frame carries on an expose run
// scope.

import { z } from "zod";
import { valueOf } from "../../../../../../wire/decode.js";
import { json } from "../../../../../../wire/encode.js";
import { Head, headed } from "../../../../../../shared/containers/frontend/request/head.js";

/**
 * A request arrived at the exposure: the provider's half of it. One
 * JSON object, the `request_id` and then the head's own members —
 * `method`, `path`, `headers`:
 *
 * ```json
 * {"request_id":7,"method":"GET","path":"/items?page=2","headers":[["accept","*\/*"]]}
 * ```
 *
 * What arrives on the channel is the connector's answer — the
 * response, as `frontend.output` frames — and the connector finishing
 * the channel is the response whole; a finish no `head` precedes is
 * the connector declining. The connector's own half is a channel it
 * opens, quoting the id this carries. One thing to ask is a struct,
 * and so no tag.
 */
export const Frame = z.object({
  /** The request, by an id unique among the requests of the scope that are not over: what the connector's half quotes. */
  request_id: z.number().int().min(0).max(0xffffffff),
  /** The request's head, flattened: its `path` is what follows the exposure's path in the URL, query included, beginning with `/`. No header of it is named `diverge.network`. */
  ...Head.shape,
}).overwrite(headed);
export type Frame = z.infer<typeof Frame>;

/** The frame as JSON, members in the Rust's order, and nothing in front of it. */
export function encode(frame: Frame): Uint8Array {
  return json(Frame, frame);
}

/** The frame out of its JSON. */
export function decode(bytes: Uint8Array): Frame {
  return Frame.parse(valueOf(bytes));
}
