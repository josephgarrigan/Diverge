// A structured decision a caller sent, numbered, with who sent it.

import { z } from "zod";
import { Creator } from "../../civilization/creator/creator.js";
import { UserStructuredDecisionsChunk } from "../../provider/endpoints/containers/agents/run/server/response/user_structured_decisions_chunk.js";

/**
 * A structured decision as it landed: the chunk, flattened in, the
 * id the log gave it, and who sent it.
 *
 * The id is the log's, a whole number, and is how a
 * `StructuredDecisionsResponse` is read against the decision it
 * answers: by the `key` the response carries. For one agent's log:
 * a decision takes one more than the highest id before it, deleted
 * since or not, `0` where there is none, and is open under its key — the later, where two
 * open decisions have one key — until the agent ceases to work, which an
 * `inactive` or an `undeployed` in the log says; a response whose `key` is an open
 * decision's takes that decision's id, and the decision is open no
 * more; any other response — no `key`, or a key no open decision has —
 * takes one more than the highest before it: an answer no decision
 * asked for. So a decision and its response share one id, whatever
 * came between them, and `decision a, decision b, response b,
 * response a, response` — the last with no key — is `0, 1, 1, 0, 2`.
 */
export const UserStructuredDecisions = z.intersection(
  z.object({
    /** The log's id for the decision. */
    id: z.number().int().nonnegative(),
    /** Who sent it, where the civilization knows. Absent for a key the civilization did not send. */
    sender: Creator.optional(),
  }),
  UserStructuredDecisionsChunk,
);
export type UserStructuredDecisions = z.infer<typeof UserStructuredDecisions>;
