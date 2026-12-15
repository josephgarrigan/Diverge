// One end of an edge: who sent, or who received.

import { z } from "zod";
import { Owner } from "../../key/owner.js";

/**
 * One party to an event, named once and for all by what never changes
 * and never by its name: an account by its identity, an agent by its
 * template and its index among those made from that template, and a
 * tool by its template and whose it is. Internally tagged on the wire
 * by `kind`, snake case: `{"kind":"account","issuer":…,"subject":…}`,
 * `{"kind":"agent","template":…,"index":…}`,
 * `{"kind":"tool","template":…,"owner":…}`.
 *
 * Another daemon's tool is never a party: it stands as the party that
 * first listed it.
 */
export const Party = z.discriminatedUnion("kind", [
  /** An account, or an administrator, over an endpoint: its identity. */
  z.object({ kind: z.literal("account"), issuer: z.string(), subject: z.string() }),
  /** An agent, by its template and its index among the agents made from it. */
  z.object({ kind: z.literal("agent"), template: z.string(), index: z.number().int().nonnegative() }),
  /** A tool: see `tools`. The tool template it was made from, by id, and whose it is: the agent, or nobody in particular — never another daemon. The agent's name is not carried: a party is told apart by what never changes. */
  z.object({ kind: z.literal("tool"), template: z.string(), owner: Owner }),
]);
export type Party = z.infer<typeof Party>;
