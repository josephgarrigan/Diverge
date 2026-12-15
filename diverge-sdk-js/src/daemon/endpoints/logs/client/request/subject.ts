// Whose log a request reads.

import { z } from "zod";
import { Owner } from "../../../../reference/owner.js";

/**
 * Whose log: `type` naming the kind, and beside it the members of the
 * reference its family names it by — `{"type":"agent","name":"alice"}`,
 * `{"type":"tool","template":…,"owner":…}`,
 * `{"type":"account","issuer":…,"subject":…}`.
 */
export const Subject = z.union([
  /** An agent's log, by name. */
  z.strictObject({ type: z.literal("agent"), name: z.string() }),
  /** An agent's log, by template and index. */
  z.strictObject({ type: z.literal("agent"), template: z.string(), index: z.number().int().nonnegative() }),
  /** A tool's log, by its template and its owner: see `tool_log`. Another daemon's tool, which an agent here lists, has one too — every call and read this daemon routed into it. */
  z.strictObject({ type: z.literal("tool"), template: z.string(), owner: Owner }),
  /** An account's command log, by its identity. */
  z.strictObject({ type: z.literal("account"), issuer: z.string(), subject: z.string() }),
  /** An administrator's command log, by the identity the daemon's configuration names. */
  z.strictObject({ type: z.literal("admin"), issuer: z.string(), subject: z.string() }),
]);
export type Subject = z.infer<typeof Subject>;
