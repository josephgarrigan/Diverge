// Who made a thing.

import { z } from "zod";
import { Agent } from "./agent.js";
import { Client } from "./client.js";
import { Tool } from "./tool.js";

/**
 * Who made a thing, as `creator` describes: the client, or an agent
 * or a tool of the client's. JSON-tagged by `type`, `client`, `agent`
 * or `tool`, beside the variant's own members.
 */
export const Creator = z.union([
  /** The client itself, over an endpoint. See `Client`. */
  z.object({ type: z.literal("client"), ...Client.shape }),
  /** An agent of the client's. See `Agent`. */
  z.object({ type: z.literal("agent"), ...Agent.shape }),
  /** A tool of the client's, one it made. See `Tool`: every shape it is read from, written as the one. */
  z.intersection(z.object({ type: z.literal("tool") }), Tool),
]);
export type Creator = z.infer<typeof Creator>;
