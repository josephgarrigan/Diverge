// One kind of chunk: `user_resource`.

import { z } from "zod";
import { EmbeddedResourceSchema } from "@modelcontextprotocol/core";
import * as rmcp from "../../../../../../../shared/mcp/rmcp.js";

/** `UserResourceChunk`'s discriminator: its `type`, always `"user_resource"`. */
export const UserResourceChunkType = z.literal("user_resource");
export type UserResourceChunkType = z.infer<typeof UserResourceChunkType>;

/**
 * An embedded resource of a delivered message.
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
 * The payload is MCP's own `EmbeddedResource`, flattened, so what the
 * caller said is expressed in the same vocabulary a tool would use to
 * return it and the model would use to say it — one content model
 * across the whole loop rather than one per direction.
 */
export const UserResourceChunk = z.object({
  /** Which kind this is. */
  type: UserResourceChunkType,
  /** Which message of the agent's inbox the part belongs to, as the civilization keyed it. Absent, the part is of no message the run was handed, and is credited to no one: what a program says of a message that went into another run than this one. A key the run was not handed is read as none. */
  key: z.string().optional(),
  /** The content, MCP's own, flattened in: its `type` is this chunk's. */
  ...rmcp.shaped(EmbeddedResourceSchema.omit({ type: true }).shape, rmcp.EMBEDDED_RESOURCE),
});
export type UserResourceChunk = z.infer<typeof UserResourceChunk>;
