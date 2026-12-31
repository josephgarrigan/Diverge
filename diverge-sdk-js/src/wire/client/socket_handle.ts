// The write half over a real socket: minting and sending.

import { ofChannel, ofScope, recognize, type Protocol } from "../cancel.js";
import type { Connection } from "../connection.js";
import { encodeClientFrame } from "../frame/client.js";
import type { Channel } from "./channel.js";
import { SendError } from "./error.js";
import type { Handle } from "./handle.js";
import type { Receiver } from "./receiver.js";
import { Registry, type Entry } from "./registry.js";
import { Router } from "./router.js";
import type { Scope } from "./scope.js";
import type { Traffic } from "./traffic.js";

/** The last `u32`; a counter past it wraps to one. */
const MAX = 0xffff_ffff;

/**
 * The `Handle` that speaks the wire itself. Scopes are minted from
 * one upward, each number skipped while a scope of that number is
 * still open, and so are this end's channels inside each scope;
 * minting a number, registering it, and writing the frame that
 * spends it are one act, so nothing that answers can arrive before
 * its receiver exists. Scope and channel `0` are never minted:
 * channel `0` is the scope's own answer, and scope `0` is the auth
 * frame's.
 *
 * Cancels (see `../cancel.ts`), by `protocol`, the table of what the
 * connection's requests say of them:
 *
 * 1. A scope's answer is armed with the request's cancel, where it has
 *    one, and a channel's with the channel's own, where it has one:
 *    let go of before its finish, the reader sends it.
 * 2. A channel request that is one of the scope's cancels waits for no
 *    room and spends none.
 * 3. A scope's cancel, sent by a caller or by a reader let go of, is
 *    sent once: it marks the scope, and ends every window under it.
 * 4. A cancel whose scope or channel is no longer the one it was made
 *    for — finished, or its number opened again — is not sent.
 * 5. A cancel's own channel is answered by its finish alone, read by
 *    nobody.
 *
 * Beside the sends: what the connection has carried, how many scopes
 * are open on it, and its close — `traffic`, `openScopes` and `close`.
 * None of the three waits on anything, a write that is slow to leave
 * least of all: that is exactly when a connection is asked what it
 * carries, and told to close.
 */
export class SocketHandle implements Handle {
  readonly #connection: Connection;
  readonly #registry: Registry;
  readonly #protocol: Protocol;
  #scopeCounter = 0;
  readonly #channelCounters = new Map<number, number>();

  constructor(connection: Connection, registry: Registry, protocol: Protocol) {
    this.#connection = connection;
    this.#registry = registry;
    this.#protocol = protocol;
  }

  /**
   * Split a connection that has done its handshake into the handle
   * that writes it and the `Router` that reads it. The router is the
   * caller's to run, for as long as the connection lasts: nothing
   * arrives anywhere until it does, and its end is the connection's.
   *
   * `protocol` is the table of the requests this connection carries:
   * what each says of cancels (see `../cancel.ts`).
   *
   * Every frame this end sends goes out through the handle, the
   * credits its readers owe among them, so each is counted where it
   * passes (see `Traffic`).
   */
  static open(connection: Connection, protocol: Protocol): { handle: SocketHandle; router: Router } {
    // A credit lost to a socket that is closing is nothing: the
    // connection is over for every stream it would have paced.
    const registry = new Registry((scope, channel, credit) => {
      try {
        handle.#write(encodeClientFrame({ kind: "credit", scope, channel, credit }));
      } catch {
        return;
      }
    });
    const handle = new SocketHandle(connection, registry, protocol);
    return { handle, router: new Router(connection, registry) };
  }

  /**
   * What the connection has carried since it was opened: see
   * `Traffic`. Read as it stands: a write that is slow to leave does
   * not hold this up.
   */
  traffic(): Traffic {
    return this.#registry.meter.traffic();
  }

  /**
   * How many scopes this end has open on the connection: each counted
   * from the request that opens it until its finish is read. None is
   * a connection nothing is being answered on: one that may be closed
   * and lose nothing. Read as it stands.
   */
  openScopes(): number {
    return this.#registry.meter.scopes();
  }

  #mintScope(): number {
    for (;;) {
      this.#scopeCounter = this.#scopeCounter >= MAX ? 1 : this.#scopeCounter + 1;
      if (!this.#registry.has(this.#scopeCounter)) {
        return this.#scopeCounter;
      }
    }
  }

  #mintChannel(scope: number, live: ReadonlySet<number>): number {
    let counter = this.#channelCounters.get(scope) ?? 0;
    for (;;) {
      counter = counter >= MAX ? 1 : counter + 1;
      if (!live.has(counter)) {
        this.#channelCounters.set(scope, counter);
        return counter;
      }
    }
  }

  /**
   * One frame out: where every frame this end sends passes, and where
   * it is counted, once the connection has taken it.
   */
  #write(bytes: Uint8Array): void {
    // A connection that was closed takes nothing: refused as one that
    // ended refuses a frame.
    if (this.#registry.closing) {
      throw new SendError("connection");
    }
    try {
      this.#connection.send(bytes);
    } catch (cause) {
      throw new SendError("connection", cause);
    }
    this.#registry.meter.wrote(bytes.length);
  }

  async sendRequest(payload: Uint8Array): Promise<Scope> {
    SendError.sendable(payload);
    const scope = this.#mintScope();
    const entry = this.#registry.open(scope, this.#protocol(payload));
    this.#registry.meter.opened();
    // Rule 1.
    const cancel = ofScope(entry.cancels);
    if (cancel !== undefined) {
      entry.responseReceiver.arm(() => this.#sendCancel(scope, entry, undefined, cancel));
    }
    try {
      this.#write(encodeClientFrame({ kind: "request", scope, payload }));
    } catch (error) {
      this.#registry.closeScope(scope);
      this.#registry.meter.closed();
      throw error;
    }
    return { scope, responseReceiver: entry.responseReceiver, requestReceiver: entry.requestReceiver };
  }

  async sendChannelRequest(scope: number, payload: Uint8Array): Promise<Channel> {
    SendError.sendable(payload);
    const opened = this.#registry.get(scope);
    if (opened === undefined || opened.cancelled) {
      throw new SendError("scope");
    }
    const cancelled = recognize(opened.cancels, payload);
    // Rule 2; otherwise the room first (see `window.ts`).
    if (cancelled === undefined) {
      const ended = await opened.asked.take();
      if (ended !== undefined) {
        throw SendError.ended(ended);
      }
    }
    const entry = this.#registry.get(scope);
    if (entry !== opened || entry.cancelled) {
      throw new SendError("scope");
    }
    // Rule 3.
    if (cancelled?.kind === "scope") {
      this.#registry.cancelScope(entry);
    }
    const channel = this.#mintChannel(scope, new Set(entry.channels.keys()));
    const responseReceiver = this.#registry.openChannel(scope, channel);
    if (responseReceiver === undefined) {
      throw new SendError("scope");
    }
    // Rule 1, for a channel that is no cancel itself.
    if (cancelled === undefined) {
      const cancel = ofChannel(entry.cancels, payload, channel);
      if (cancel !== undefined) {
        responseReceiver.arm(() => this.#sendCancel(scope, entry, [channel, responseReceiver], cancel));
      }
    }
    try {
      this.#write(encodeClientFrame({ kind: "channel_request", scope, channel, payload }));
    } catch (error) {
      this.#registry.closeChannel(scope, channel);
      throw error;
    }
    return { channel, responseReceiver };
  }

  /**
   * Send the cancel a reader carried when it was let go of: rules 3,
   * 4 and 5. It needs no room, so it is written at once, and a send
   * that fails is the connection gone, which ends what it would have
   * stopped anyway.
   */
  #sendCancel(scope: number, made: Entry, channel: readonly [number, Receiver<Uint8Array>] | undefined, payload: Uint8Array): void {
    const entry = this.#registry.get(scope);
    // Rule 4, for the scope; rule 3.
    if (entry !== made || entry.cancelled) {
      return;
    }
    if (channel === undefined) {
      this.#registry.cancelScope(entry);
    } else if (entry.channels.get(channel[0]) !== channel[1]) {
      // Rule 4, for the channel.
      return;
    }
    const number = this.#mintChannel(scope, new Set(entry.channels.keys()));
    // Rule 5: registered, so its finish has somewhere to land, and let
    // go of at once.
    this.#registry.openChannel(scope, number)?.letGo();
    try {
      this.#write(encodeClientFrame({ kind: "channel_request", scope, channel: number, payload }));
    } catch {
      this.#registry.closeChannel(scope, number);
    }
  }

  /**
   * Answer a channel the server opened. A scope that is not open, or
   * that this end cancelled, or a channel the server never opened in
   * it, is the `scope` error: nothing the server would read.
   */
  async sendChannelResponse(scope: number, channel: number, payload: Uint8Array): Promise<void> {
    const entry = this.#registry.get(scope);
    const window = entry === undefined || entry.cancelled ? undefined : entry.answers.get(channel);
    if (window === undefined) {
      throw new SendError("scope");
    }
    // The room first (see `../credit.ts`).
    const ended = await window.take();
    if (ended !== undefined) {
      throw SendError.ended(ended);
    }
    if (!this.#holds(scope)) {
      throw new SendError("scope");
    }
    this.#write(encodeClientFrame({ kind: "channel_response", scope, channel, payload }));
  }

  /**
   * End an answer on a channel the server opened. A scope that is not
   * open, or that this end cancelled, is the `scope` error, and nothing
   * is sent: the scope is over, and so is every answer in it.
   */
  async sendChannelResponseFinish(scope: number, channel: number): Promise<void> {
    if (!this.#holds(scope)) {
      throw new SendError("scope");
    }
    this.#registry.get(scope)?.answers.delete(channel);
    this.#write(encodeClientFrame({ kind: "channel_response_finish", scope, channel }));
  }

  /**
   * Resolves once this end's answer on the server's channel `channel`
   * in `scope` is over before its own finish: the scope finished, this
   * end cancelled it, or the connection ended — or at once for a
   * channel this end does not hold. What an answer that follows a
   * source of its own waits on beside that source, so that it ends
   * with its scope however quiet the source is. No server cancels an
   * answer: while the scope is open, the answer is wanted.
   */
  async answerOver(scope: number, channel: number): Promise<void> {
    const entry = this.#registry.get(scope);
    const window = entry === undefined || entry.cancelled ? undefined : entry.answers.get(channel);
    if (window !== undefined) {
      await window.over();
    }
  }

  /** Whether this end still has `scope` open, and has not cancelled it. */
  #holds(scope: number): boolean {
    const entry = this.#registry.get(scope);
    return entry !== undefined && !entry.cancelled;
  }

  /**
   * Close the connection, whoever else holds this handle. The rules:
   *
   * 1. It waits on nothing. The word is said at once: the router
   *    reads nothing more and returns, and every send from then on is
   *    refused as a connection that ended refuses one.
   * 2. The socket goes behind what was sent. Every frame the
   *    connection had taken leaves first, and the transport closes
   *    after the last of them, as `Connection.close` says; nothing
   *    here waits for that.
   * 3. Whatever was open on it ends as on a connection lost, at once:
   *    every receiver closes and every window ends. Nothing is
   *    finished or cancelled first: a caller that means to end what
   *    it opened does so before it closes.
   * 4. Once. A second close changes nothing.
   */
  close(): void {
    // Rule 4.
    if (this.#registry.closing) {
      return;
    }
    // Rule 1.
    this.#registry.closing = true;
    // Rule 3.
    this.#registry.closeAll();
    // Rule 2.
    this.#connection.close();
  }
}
