// The step in front: the handshake, as the connector.

import type { Connection } from "../connection.js";
import type { Authenticator, Peer } from "../handshake/index.js";
import { connect } from "../handshake/connect.js";

/** The address a dialler hands its authenticator: the platform's `WebSocket` never says whom it reached. */
const UNSPECIFIED = "0.0.0.0";

/**
 * The handshake from the end that dialled — `handshake.connect`, the
 * civilization's address being unspecified, since the platform's socket
 * never says it — with the socket closed on every failure: a failed
 * handshake is a close and nothing else, in either direction. The
 * router starts only once this resolves, so no auth frame ever
 * reaches it.
 */
export async function authorize(connection: Connection, authenticator: Authenticator): Promise<Peer> {
  try {
    return (await connect(connection, authenticator, UNSPECIFIED)).peer;
  } catch (error) {
    connection.close();
    throw error;
  }
}
