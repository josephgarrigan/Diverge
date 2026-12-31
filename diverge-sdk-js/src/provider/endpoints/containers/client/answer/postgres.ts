// A database connection the container opened, carried to the
// caller's database.

import type { Handle } from "../../../../../wire/client/handle.js";
import type { PostgresDialer } from "../../../../client/postgres_dialer.js";
import type { Connect } from "../../../../../shared/containers/postgres/request/connect.js";
import * as postgres from "../../../../../shared/containers/postgres/response/frame.js";
import type { Encoders } from "../encoders.js";
import { conduit } from "./conduit.js";
import { respondPieces } from "./send.js";

/**
 * The pair: the dialer is offered the connection, its id and the
 * scope it reaches; declined, the
 * provider's channel is finished with nothing. Accepted, this end
 * opens its own half — the family's `postgres` channel request,
 * quoting the id alone —
 * whose pieces the dialer reads, while everything the database says
 * goes out on the provider's channel, in pieces of at most the chunk
 * size, until the dialer's stream ends; then the finish, which is the
 * database closing the connection.
 */
export function answer(handle: Handle, scope: number, channel: number, connect: Connect, dialer: PostgresDialer, encoders: Encoders): Promise<void> {
  return conduit(
    handle,
    scope,
    channel,
    encoders.postgres_half(connect.connection_id),
    // As it came, whatever its size: a piece over `CHUNK_SIZE` is the
    // dialer's to refuse, which has the words of the database's own
    // protocol.
    (payload) => payload,
    (fromContainer) => dialer.dial(connect.connection_id, connect.scope, fromContainer),
    (piece) => respondPieces(handle, scope, channel, piece, postgres.encode),
  );
}
