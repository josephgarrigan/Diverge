// The read loop: frames in, and off to whoever registered for them.

import { AUTH, CHANNEL_REQUEST, CHANNEL_RESPONSE, CHANNEL_RESPONSE_FINISH, CREDIT, RESPONSE, RESPONSE_FINISH } from "../frame/kind.js";
import { HEADER_LEN, splitHeader } from "../frame/header.js";
import type { Connection } from "../connection.js";
import { Kind, REQUESTS, RESPONSES, Window, file as fileInto } from "../credit.js";
import type { Receiver } from "./receiver.js";
import type { Registry } from "./registry.js";

/**
 * A token arrived after the handshake: what `Router.run` resolves to
 * instead of ending cleanly. Each end sends one token, in the
 * handshake done before the router existed; a far end presenting
 * another is disagreeing about what the handshake is, and routing
 * stopped where the disagreement started.
 */
export class InvalidAuthorize extends Error {
  constructor() {
    super("a token arrived after the handshake");
    this.name = "InvalidAuthorize";
  }
}

/**
 * One connection's inbound half. Reads frames and forwards each one
 * WHOLE, header included, to the receiver its scope and channel name:
 * a response or its finish to the scope's own, a channel request the
 * server opens to the scope's request receiver — its window made
 * first, for whoever answers it — and a channel response or its finish
 * to the channel this end opened. A credit gives room to the window it
 * names; one of a kind this revision does not know is nothing. A frame
 * whose scope or channel is not open is dropped, as is
 * a runt; an auth frame after the handshake ends the loop, with
 * `InvalidAuthorize`; a frame
 * that finds its receiver full broke the credit rules and ends the
 * connection. Every frame read is counted, decoded or not (see
 * `Meter`), and a scope's finish takes the scope out of the count of
 * those open. Told that the connection is being closed (see
 * `SocketHandle.close`), the loop reads nothing more and ends.
 * However the loop ends, every receiver closes and every window ends:
 * a send that waits for room on a connection that is over returns.
 */
export class Router {
  readonly #connection: Connection;
  readonly #registry: Registry;

  constructor(connection: Connection, registry: Registry) {
    this.#connection = connection;
    this.#registry = registry;
  }

  /** Read until the connection ends, or is closed: `undefined`, or `InvalidAuthorize` for a token after the handshake. */
  async run(): Promise<InvalidAuthorize | undefined> {
    try {
      for await (const bytes of this.#connection.frames) {
        // Told to close: what arrived before the word is not read.
        if (this.#registry.closing) {
          return undefined;
        }
        this.#registry.meter.read(bytes.length);
        if (bytes.length < HEADER_LEN) {
          continue;
        }
        const { type, scope, channel } = splitHeader(bytes);
        if (type === AUTH) {
          this.#connection.close();
          return new InvalidAuthorize();
        }
        const entry = this.#registry.get(scope);
        if (entry === undefined) {
          continue;
        }
        let filed = true;
        switch (type) {
          case RESPONSE:
            filed = file(entry.responseReceiver, bytes);
            break;
          case RESPONSE_FINISH:
            filed = file(entry.responseReceiver, bytes);
            this.#registry.closeScope(scope);
            this.#registry.meter.closed();
            break;
          case CHANNEL_REQUEST:
            entry.answers.set(channel, new Window());
            filed = file(entry.requestReceiver, bytes);
            break;
          case CHANNEL_RESPONSE:
            filed = file(entry.channels.get(channel), bytes);
            break;
          case CHANNEL_RESPONSE_FINISH:
            filed = file(entry.channels.get(channel), bytes);
            this.#registry.closeChannel(scope, channel);
            break;
          case CREDIT: {
            const kind = Kind.of(bytes[HEADER_LEN]);
            if (kind === REQUESTS) {
              entry.asked.apply(kind);
            } else if (kind === RESPONSES) {
              entry.answers.get(channel)?.apply(kind);
            }
            break;
          }
          default:
            break;
        }
        if (!filed) {
          this.#connection.close();
          return undefined;
        }
      }
      return undefined;
    } finally {
      this.#registry.closeAll();
    }
  }
}

/** File a frame (rule 7 in `../credit.ts`): `false` if its receiver was full. */
function file(receiver: Receiver<Uint8Array> | undefined, bytes: Uint8Array): boolean {
  return fileInto(receiver, bytes) === undefined;
}
