// One kind of chunk: `user_structured_decisions`.

import { z } from "zod";
import { Decision } from "../../../../../../../shared/containers/structured_decisions/decision.js";

/** `UserStructuredDecisionsChunk`'s discriminator: its `type`, always `"user_structured_decisions"`. */
export const UserStructuredDecisionsChunkType = z.literal("user_structured_decisions");
export type UserStructuredDecisionsChunkType = z.infer<typeof UserStructuredDecisionsChunkType>;

/**
 * A structured decision of the caller's, landing: the whole decision
 * — its key, its content, its questions — as the program takes it: the
 * first chunk of the run it starts, or said when the program takes one
 * enqueued onto that run. One chunk, where a chat message is one per
 * content block: a decision is asked whole. Its key is what its answer
 * carries back.
 */
export const UserStructuredDecisionsChunk = z.object({
  /** Which kind this is. */
  type: UserStructuredDecisionsChunkType,
  /** The decision, flattened in: `key`, `content`, `questions`. */
  ...Decision.shape,
  /** MCP's general field: any members. */
  _meta: z.record(z.string(), z.unknown()).optional(),
});
export type UserStructuredDecisionsChunk = z.infer<typeof UserStructuredDecisionsChunk>;
