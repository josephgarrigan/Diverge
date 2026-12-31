// Where the server half listens: WebSocket upgrades accepted on a Node
// host, each made a connection, handshaken as its connectee, and
// handed over as a session.
//
// The one file of the wire that names a transport the platform's
// globals do not have — `ws`'s server, which Node, Deno's and Bun's
// Node compatibility, on Windows, macOS and Linux alike, all run — so
// it is exported from `@diverge/sdk/node` alone and never from the
// wire's own index.

import { WebSocket, WebSocketServer, type RawData } from "ws";
import { MAX_MESSAGE_SIZE } from "../../limits.js";
import type { Protocol } from "../cancel.js";
import { Connection } from "../connection.js";
import { accept } from "../handshake/accept.js";
import type { Authenticator } from "../handshake/authenticator.js";
import type { Peer } from "../handshake/peer.js";
import { Session } from "./session.js";

/** Where and how to listen. */
export interface ListenOptions {
  /** The address to bind; every interface when absent. */
  readonly host?: string;
  /** The port to bind; `0` for one the system chooses, which `Listening.port` then says. */
  readonly port: number;
  /** What each request the connections carry says of cancels: the protocol's own table. */
  readonly protocol: Protocol;
  /** This end's side of every handshake, as the connectee. */
  readonly authenticator: Authenticator;
  /** Each connection whose handshake completed: its session, and the client, verified. */
  readonly serve: (session: Session, peer: Peer) => void;
  /** Each connection whose handshake did not complete, closed already: why, for the log. Nothing of it reached the client, which sees only the close. */
  readonly refused?: (error: unknown, address: string) => void;
}

/** A listener that is listening. */
export interface Listening {
  /** The port bound. */
  readonly port: number;
  /** Stop listening, and close every connection still open. */
  close(): Promise<void>;
}

/** A message's bytes, whatever shape `ws` handed them in, copied out of any pool they sat in. */
function bytesOf(data: RawData): Uint8Array {
  if (Array.isArray(data)) {
    const out = new Uint8Array(data.reduce((length, part) => length + part.length, 0));
    let at = 0;
    for (const part of data) {
      out.set(part, at);
      at += part.length;
    }
    return out;
  }
  return data instanceof ArrayBuffer ? new Uint8Array(data.slice(0)) : new Uint8Array(data);
}

/** The peer's IP address, without the IPv4-mapped prefix a dual-stack socket gives it; `0.0.0.0` where the socket will not say. */
function addressOf(remote: string | undefined): string {
  if (remote === undefined) {
    return "0.0.0.0";
  }
  return remote.startsWith("::ffff:") ? remote.slice("::ffff:".length) : remote;
}

/**
 * A socket `ws` accepted, as a `Connection`: binary messages in,
 * whole, in order — text skipped, as no message of this protocol is
 * text — binary messages out, and the socket's close or error its end.
 */
export function accepted(socket: WebSocket): Connection {
  const carried = Connection.carried({
    get open() {
      return socket.readyState === WebSocket.OPEN;
    },
    send: (bytes) => socket.send(bytes, { binary: true }),
    close: () => socket.close(),
  });
  socket.on("message", (data, binary) => {
    if (binary) {
      carried.arrive(bytesOf(data));
    }
  });
  socket.on("close", () => carried.end());
  socket.on("error", () => carried.end());
  return carried.connection;
}

/**
 * Listen for connections, at any path. Each upgrade is made a
 * connection; its handshake is made as the connectee through
 * `authenticator`, the client's address being what the socket says;
 * one that does not complete is closed, and nothing more is said to
 * it; one that does is handed to `serve` as a `Session` on the sealed
 * connection, beside the client it is with.
 */
export function listen(options: ListenOptions): Promise<Listening> {
  return new Promise((resolve, reject) => {
    const server = new WebSocketServer({ ...(options.host === undefined ? {} : { host: options.host }), port: options.port, maxPayload: MAX_MESSAGE_SIZE });
    server.on("connection", (socket, request) => {
      const address = addressOf(request.socket.remoteAddress);
      const connection = accepted(socket);
      accept(connection, options.authenticator, address).then(
        ({ connection: sealed, peer }) => options.serve(new Session(sealed, options.protocol), peer),
        (error: unknown) => {
          connection.close();
          options.refused?.(error, address);
        },
      );
    });
    server.once("error", reject);
    server.once("listening", () => {
      server.off("error", reject);
      const bound = server.address();
      resolve({
        port: typeof bound === "object" && bound !== null ? bound.port : options.port,
        close: () =>
          new Promise<void>((done) => {
            for (const client of server.clients) {
              client.terminate();
            }
            server.close(() => done());
          }),
      });
    });
  });
}
