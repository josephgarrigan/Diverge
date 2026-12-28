// Where the civilization stands with a provider.

import { z } from "zod";
import { Frame as Info } from "../../../provider/endpoints/info/server/response/frame.js";

/**
 * The civilization's standing with one provider, as a list or a get
 * reports it: no connection; at least one connection the civilization
 * uses, with what the provider answered the civilization's `info` ask,
 * cached for the connection's life; or a connection the civilization holds
 * open and never uses, the provider having answered a version that is
 * not the civilization's own. The civilization keeps any number of connections to
 * a provider, and the standing is the provider's, whatever their
 * number. An object tagged by `type`.
 */
export const Status = z.discriminatedUnion("type", [
  /** The civilization holds no connection to the provider. `reason`, in the civilization's words: why its last dial did not make a connection, or that its last connection ended; absent for a provider no connection was yet made or tried with, and for one that is disabled. A provider the civilization dials is dialled again five seconds after a dial that failed, whatever it says. */
  z.object({ type: z.literal("disconnected"), reason: z.string().optional() }),
  /** The civilization holds a connection it uses, and this is what the provider answered its `info` ask. */
  z.object({ type: z.literal("connected"), info: Info }),
  /** The civilization holds a connection it never uses: the provider's version is not the civilization's. */
  z.object({ type: z.literal("different_version"), info: Info }),
]);
export type Status = z.infer<typeof Status>;

/** Whether the civilization uses the provider now: `connected`, and nothing else. */
export function connected(status: Status): boolean {
  return status.type === "connected";
}
