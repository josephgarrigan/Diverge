// The civilization a container's program connects to, one connection at a
// time.

import type * as client from "../../shared/containers/civilization/client/frame.js";
import type * as server from "../../shared/containers/civilization/server/frame.js";

/**
 * What takes a civilization connection a container's program opened: the
 * civilization's session for that connection, which the caller holds for
 * the connection's life.
 *
 * Every time a program in the container dials its proxy's `/civilization`,
 * the provider announces the connection under an id and this is asked
 * for it. Taking it means handing back the server frames the civilization
 * sends on it; declining means handing back `undefined`, which
 * finishes the provider's half with nothing and closes the program's
 * socket. See `shared.containers.civilization` for the pair of channels a
 * connection is.
 *
 * Both directions: `fromProgram` carries every client frame the
 * program sends, in order, and ends when the program's socket ends;
 * the iterable handed back carries every server frame the civilization
 * sends, in order, and its end closes the program's socket. Neither
 * side is read by anything between: the program mints the scopes and
 * the channels, as a client of the civilization does.
 *
 * The permissions are the container's: nothing here carries a
 * credential, and the session is served under the permissions the
 * container's program declared at its registration, which the caller
 * holds from the run's `Registrar` ask. Two connections of one
 * container are two sessions.
 */
export interface Civilization {
  /** Take the connection, or decline it with `undefined`. Nothing is retried. */
  connect(connectionId: number, fromProgram: AsyncIterable<client.Owned>): Promise<AsyncIterable<server.Owned> | undefined>;
}
