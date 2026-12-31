// May this request be served?

import { z } from "zod";
import { Creator } from "../../../../civilization/creator/creator.js";
import { valueOf } from "../../../../wire/decode.js";
import { json } from "../../../../wire/encode.js";

/** The question, JSON on every hop, the program's included: `{"caller":…,"path":…,"request":…}`. */
export const Request = z.object({
  /** Who put it: an account, an agent or a tool, in the form a `Creator` has. */
  caller: Creator,
  /** The request's path, as the civilization names it: `agents/message`, `agents/templates/create`, `logs/list`. */
  path: z.string(),
  /** The request's body, whole, `relay` and every credential in it included. */
  request: z.json(),
});
export type Request = z.infer<typeof Request>;

/** Its JSON, and nothing in front of it. */
export function encode(request: Request): Uint8Array {
  return json(Request, request);
}

/** The request out of its JSON. */
export function decode(bytes: Uint8Array): Request {
  return Request.parse(valueOf(bytes));
}
