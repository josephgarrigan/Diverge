// A civilization, dialled: the socket, the handshake, the two halves.

import type { Protocol } from "../cancel.js";
import { Connection } from "../connection.js";
import type { Authenticator, Peer } from "../handshake/index.js";
import { authorize } from "./authorize.js";
import type { InvalidAuthorize } from "./router.js";
import { SocketHandle } from "./socket_handle.js";

/** Why `dial` made no connection: no socket, or a handshake that did not complete. */
export type DialErrorKind = "dial" | "handshake";

/**
 * Why `dial` made no connection. `dial`: the socket could not be made —
 * the address did not resolve, nothing listens there, or the
 * WebSocket upgrade was refused. `handshake`: the socket was made and
 * the handshake did not complete — this end had no token, the civilization
 * closed, or its answer was not accepted. The cause is the
 * `ConnectionError` or the `HandshakeError` that said so.
 */
export class DialError extends Error {
  /** Which. */
  readonly kind: DialErrorKind;

  constructor(kind: DialErrorKind, cause?: unknown) {
    super(kind === "dial" ? "the civilization could not be dialled" : "the handshake did not complete", cause === undefined ? undefined : { cause });
    this.name = "DialError";
    this.kind = kind;
  }
}

/**
 * The URL for `address`: the address itself when it carries a
 * scheme — `wss://civilization.example/` — and otherwise `ws://` in front
 * of it and `/` behind. The civilization accepts the upgrade at any path.
 */
export function url(address: string): string {
  return address.includes("://") ? address : `ws://${address}/`;
}

/**
 * The civilization at `address` dialled, the handshake made as its
 * connector — this end's token presented and its key proven, the
 * civilization's own token verified and the civilization held to the key it
 * names, both through `authenticator` — the connection sealed, so
 * every frame after the handshake crosses the socket encrypted, and
 * split: the handle every request is put on, the router's run — the
 * read loop, already running, whose completion is the connection's
 * end however it ended — and the civilization, verified. A socket that
 * could not be made, or a handshake that did not complete, is the
 * `DialError` of that kind, the socket closed.
 *
 * `protocol` is what each request the connection carries says of
 * cancels (see `../cancel.ts`): for a civilization, `civilization.endpoints.cancels`.
 * It arms every reader the handle gives back with the cancel it sends
 * when it is let go of.
 */
export async function dial(
  address: string,
  authenticator: Authenticator,
  protocol: Protocol,
): Promise<{ handle: SocketHandle; run: Promise<InvalidAuthorize | undefined>; peer: Peer }> {
  let connection: Connection;
  try {
    connection = await Connection.open(url(address));
  } catch (cause) {
    throw new DialError("dial", cause);
  }
  let peer: Peer;
  try {
    peer = await authorize(connection, authenticator);
  } catch (cause) {
    throw new DialError("handshake", cause);
  }
  const { handle, router } = SocketHandle.open(connection, protocol);
  const run = router.run();
  return { handle, run, peer };
}
