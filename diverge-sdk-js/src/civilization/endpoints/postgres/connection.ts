// One connection open through the database: a container's, or a
// client's.

import { z } from "zod";
import { UtcDateTime } from "../../time.js";
import type { Keyed } from "../../../shared/listing/keyed.js";
import { Creator } from "../../creator/creator.js";
import { Container } from "./container.js";
import { Compartment } from "./compartments/compartment.js";

/** A connection's own members before its holder. */
const Head = z.object({
  /** The civilization's number for this connection, given when it is opened and never again: what tells two connections of one holder apart, and what a listing keys by. */
  id: z.number().int().nonnegative(),
});

/** A connection's own members after its holder, where the Rust flattens it. */
const Tail = z.object({
  /** The compartment it reaches, the one its holder named. */
  compartment: Compartment,
  /** When it was opened, by the civilization's clock: an RFC 3339 timestamp in UTC. */
  opened: UtcDateTime,
});

/**
 * One connection held open through the database now: the civilization's
 * number for it, who holds it — the `Holder`, flattened, so the item
 * carries `container` or `client`, one of the two — which compartment
 * the connection reaches, and when it was opened. A holder of several
 * is listed once per connection, each by its id. A list sends them
 * oldest opened first.
 */
export const Connection = z.union([
  /** Held by a container, whose driver opened it. */
  z.object({ ...Head.shape, container: Container, ...Tail.shape }),
  /** Held by whoever opened it with a `compartments.connect`. */
  z.object({ ...Head.shape, client: Creator, ...Tail.shape }),
]);
export type Connection = z.infer<typeof Connection>;

/** Keyed by the id. */
export const key: Keyed<Connection> = (connection) => connection.id;
