// One kind of chunk: `structured_decisions_response`.

import { z } from "zod";
import { Answer } from "../../../../../../../shared/containers/structured_decisions/answer.js";

/** `StructuredDecisionsResponseChunk`'s discriminator: its `type`, always `"structured_decisions_response"`. */
export const StructuredDecisionsResponseChunkType = z.literal("structured_decisions_response");
export type StructuredDecisionsResponseChunkType = z.infer<typeof StructuredDecisionsResponseChunkType>;

/**
 * The agent's answers to a structured decision: one answer for each
 * question, keyed by the question's id, each of the kind its question
 * is. Whole, never a delta.
 *
 * Its `key` is the decision's it answers, as the decision carried it:
 * what ties the two, since a run a decision started takes more
 * decisions, and the program answers them in any order. It is said
 * before that run ends, and in no later one. With no `key`,
 * or one no unanswered decision of its run carried, it answers none, and the
 * civilization's log keeps it as answers no decision asked for.
 */
export const StructuredDecisionsResponseChunk = z.object({
  /** Which kind this is. */
  type: StructuredDecisionsResponseChunkType,
  /** The key of the decision answered. Absent, it answers none. */
  key: z.string().optional(),
  /** Each question's answer, by the question's id. */
  decisions: z.record(z.string(), Answer),
  /** MCP's general field: any members. */
  _meta: z.record(z.string(), z.unknown()).optional(),
});
export type StructuredDecisionsResponseChunk = z.infer<typeof StructuredDecisionsResponseChunk>;
