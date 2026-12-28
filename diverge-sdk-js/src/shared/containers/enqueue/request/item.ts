// What one enqueue hands the agent: chat messages, or one decision.

import { z } from "zod";
import { Decision } from "../../structured_decisions/decision.js";
import { Message } from "./message.js";

/**
 * What an enqueue hands the agent, what a run inside the container is
 * started with, and what the program's own enqueue is handed: one or
 * more chat messages, or exactly one structured decision. Internally
 * tagged by `type`, snake case:
 * `{"type":"chat","messages":[…]}`,
 * `{"type":"structured_decisions","key":…,"content":[…],"questions":[…]}`.
 */
export const Item = z.discriminatedUnion("type", [
  /** Chat: a batch of messages, in order, each under its key. */
  z.object({ type: z.literal("chat"), messages: z.array(Message) }),
  /** One structured decision: see `Decision`. */
  z.object({ type: z.literal("structured_decisions"), ...Decision.shape }),
]);
export type Item = z.infer<typeof Item>;
