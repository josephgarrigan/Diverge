// Whether, and how often, a link dials again after its connection
// ends.

import { z } from "zod";

/** How long a link waits by default before it dials again, in seconds: as long as the civilization waits before it dials a provider again. */
export const DEFAULT_PAUSE = 5;

/**
 * Whether a `Link` dials again by itself after its connection ends or a
 * dial fails, and how long it waits first. `never`: the first use
 * dials, a connection that ended stays ended, and only a reset puts the
 * link back to dial on the next use. A whole number of seconds, at
 * least `1`: dialled at start, and dialled again this long after every
 * failed dial and every connection that ended, for as long as the
 * redial runs; a reset dials at once. On the wire of a document,
 * `redial: never` or `redial: 5`; the default is `DEFAULT_PAUSE`.
 */
export const Redial = z.union([z.literal("never"), z.number().int().min(1)]);
export type Redial = z.infer<typeof Redial>;
