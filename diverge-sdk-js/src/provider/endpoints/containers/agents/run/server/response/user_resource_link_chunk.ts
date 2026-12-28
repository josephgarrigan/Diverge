// One kind of chunk: `user_resource_link`.

import { z } from "zod";
import { ResourceSchema } from "@modelcontextprotocol/core";
import * as rmcp from "../../../../../../../shared/mcp/rmcp.js";

/** `UserResourceLinkChunk`'s discriminator: its `type`, always `"user_resource_link"`. */
export const UserResourceLinkChunkType = z.literal("user_resource_link");
export type UserResourceLinkChunkType = z.infer<typeof UserResourceLinkChunkType>;

/**
 * A resource link of a delivered message.
 *
 * One block of the message, whole, at the position the message landed:
 * between the tool responses it was folded in behind, or opening the
 * next turn when the assistant had already finished, or first of all,
 * for the message a run started on. A message's parts arrive
 * consecutively, in the message's order, each under its `key`; a
 * message is its run of parts under one key. The stream's order is the
 * only statement of WHERE; a part is the statement of THAT, and of
 * WHICH.
 *
 * The payload is MCP's own `Resource`, flattened, so what the caller
 * said is expressed in the same vocabulary a tool would use to return
 * it and the model would use to say it — one content model across the
 * whole loop rather than one per direction.
 */
export const UserResourceLinkChunk = z.object({
  /** Which kind this is. */
  type: UserResourceLinkChunkType,
  /** Which message of the agent's inbox the part belongs to, as the civilization keyed it. Absent, the part is of no message the run was handed, and is credited to no one: what a program says of a message that went into another run than this one. A key the run was not handed is read as none. */
  key: z.string().optional(),
  /** The content, MCP's own, flattened in: its `type` is this chunk's. */
  ...rmcp.shaped(ResourceSchema.shape, rmcp.RESOURCE),
});
export type UserResourceLinkChunk = z.infer<typeof UserResourceLinkChunk>;
