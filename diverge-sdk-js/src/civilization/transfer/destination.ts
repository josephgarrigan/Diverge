// The two places a transfer lands.

import { z } from "zod";
import { Agent } from "../reference/agent.js";
import { Tool } from "../reference/tool.js";

/**
 * Where a transfer puts what it copies: at a path in an agent's container, or
 * at a path in a tool's. Untagged JSON, told apart by its members —
 * `{"agent":…,"path":…}`, `{"tool":…,"path":…}` — and an object with members of
 * both does not decode.
 *
 * # What lands where
 *
 * A file source lands at `path`, replaced whole, as a `write` replaces it. A
 * directory source lands as `path`: each file of it at `path` joined with the
 * file's path within the source, every parent made, and nothing already at the
 * destination removed — a file there that the source has no file for stays. An
 * agent or a tool that is not running is started for the transfer, and held up
 * until it finishes.
 */
export const Destination = z.union([
  /** A path in an agent's container. */
  z.strictObject({ agent: Agent, path: z.array(z.string()) }),
  /** A path in a tool's container. */
  z.strictObject({ tool: Tool, path: z.array(z.string()) }),
]);
export type Destination = z.infer<typeof Destination>;
