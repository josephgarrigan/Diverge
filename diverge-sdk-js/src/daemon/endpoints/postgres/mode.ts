// Which database the daemon serves: its own, or one it dials.

import { z } from "zod";

/**
 * Which database the daemon splices container connections onto, and
 * keeps its own records in: its configuration, as a get answers it.
 * One object naming its kind: `{"kind":"local"}`, or
 * `{"kind":"remote","url":…}`, the URL with its password taken out.
 */
export const Mode = z.discriminatedUnion("kind", [
  /** A Postgres the daemon runs itself, beside it. */
  z.object({ kind: z.literal("local") }),
  /** A Postgres the daemon dials, wherever the URL says. */
  z.object({
    kind: z.literal("remote"),
    /**
     * Where to dial and as whom, as a Postgres URL; a password in it is
     * kept and never answered. The server is Postgres 16 or newer, and
     * the role the URL names holds `CREATEROLE` and `CREATEDB`, or is a
     * superuser: each compartment is a role and a database the daemon
     * makes. One daemon serves one server; two on one server are not
     * supported.
     */
    url: z.string(),
  }),
]);
export type Mode = z.infer<typeof Mode>;
