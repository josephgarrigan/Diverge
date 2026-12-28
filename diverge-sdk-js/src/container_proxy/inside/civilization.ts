// The civilization, reached through the proxy.

import { cancels } from "../../civilization/endpoints/cancels.js";
import { Connection } from "../../wire/connection.js";
import type { Handle } from "../../wire/client/handle.js";
import { SocketHandle } from "../../wire/client/socket_handle.js";
import { Error } from "./error.js";
import { url } from "./inside_port.js";

/** The path the proxy serves the civilization protocol on. */
const CIVILIZATION = "/civilization";

/** Where the program dials the civilization: the proxy, on the loopback. */
export function civilizationUrl(): string {
  return url(CIVILIZATION, "ws");
}

/**
 * Dial the civilization through the proxy, and hold the connection.
 *
 * What comes back is a `Handle` of the civilization protocol's own wire, on
 * which every endpoint's `client.execute` under `civilization.endpoints`
 * runs as it would for any client: the program mints scopes and
 * channels, the civilization answers, and the proxy carries every frame
 * between them. No credential is presented and none is asked for — the
 * connection is served under the permissions the container's program
 * declared in its `register` answer, and the proxy is the trust
 * boundary — so there is no handshake, and the first frame on the
 * socket is the first request. The router that reads the socket runs
 * on its own until the socket closes. Either kind of container dials
 * it: an agent container's program and a tool container's alike.
 *
 * A program may dial more than once; each connection is its own, with
 * scopes of its own.
 */
export async function dialCivilization(): Promise<Handle> {
  let connection: Connection;
  try {
    connection = await Connection.open(civilizationUrl());
  } catch (cause) {
    throw new Error("civilization_dial", cause);
  }
  const { handle, router } = SocketHandle.open(connection, cancels);
  void router.run();
  return handle;
}
