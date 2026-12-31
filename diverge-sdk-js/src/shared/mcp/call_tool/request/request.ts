// What a `call tool` asks.

import type { z } from "zod";
import { CallToolRequestParamsSchema } from "../../rmcp.js";
import { json } from "../../../../wire/encode.js";
import { valueOf } from "../../../../wire/decode.js";

/** `tools/call`: the params, MCP's own — the tool's name and its arguments. */
export type Request = z.infer<typeof CallToolRequestParamsSchema>;

/** Its JSON, and nothing in front of it: the tag that says which exchange belongs to whichever frame carries it. */
export function encode(request: Request): Uint8Array {
  return json(CallToolRequestParamsSchema, request);
}

/** The request out of its JSON: MCP's params, parsed. */
export function decode(bytes: Uint8Array): Request {
  return CallToolRequestParamsSchema.parse(valueOf(bytes));
}
