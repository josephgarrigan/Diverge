// One request a requester put to the civilization, as its log keeps it.

import { z } from "zod";

/**
 * One request: where it went, what it said, and whether the civilization
 * let it through. See the rules in `command_log`.
 */
export const Command = z.object({
  /** The request's path, as the civilization names it: `agents/message`, `agents/templates/create`, `logs`. */
  path: z.string(),
  /** The request's body as sent, but that the `arguments` of a template made by `agents/templates/create` or `tools/templates/create` are replaced. */
  request: z.json(),
  /** Whether the civilization let it through: false exactly when it answered `Forbidden`. */
  allowed: z.boolean(),
});
export type Command = z.infer<typeof Command>;
