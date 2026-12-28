// One request, as a list of the requests made of the caller holds it.

import { z } from "zod";
import { UtcDateTime } from "../../../../../time.js";
import { ContentBlockSchema } from "../../../../../../shared/mcp/rmcp.js";
import { Creator } from "../../../../../creator/creator.js";
import type { Keyed } from "../../../../../../shared/listing/keyed.js";
import { RequestId } from "../../../id.js";

/** One pending request made of the caller. */
export const Request = z.object({
  /** What the request is known by: what an answer to it names. */
  id: RequestId,
  /** The request: content blocks, as its creator wrote them. The civilization reads none of it. */
  request: z.array(ContentBlockSchema),
  /** Whether the request takes an answer, as its creator said at its create. `false`: an answer is not taken, and the request stands until its creator takes it back. */
  respondable: z.boolean(),
  /** Who made the request: an account, by its identity, or an agent or a tool, as the civilization names a party. Whom an answer goes to. */
  from: Creator,
  /** When the request was made: an RFC 3339 timestamp in UTC. */
  created: UtcDateTime,
});
export type Request = z.infer<typeof Request>;

/** Keyed by the id. */
export const key: Keyed<Request> = (request) => request.id;
