// The link: the one connection a native side holds for its page, and
// the page's two commands about it.

import type { Protocol } from "../cancel.js";
import { SendError } from "../client/error.js";
import { dial } from "../client/dial.js";
import type { SocketHandle } from "../client/socket_handle.js";
import type { Authenticator } from "../handshake/authenticator.js";
import { WIRE_RESET, WIRE_STATUS } from "./commands.js";
import { DEFAULT_PAUSE, type Redial } from "./redial.js";
import { refusalOf, type Refusal } from "./refusal.js";
import { WireStatus } from "./status.js";
import type { Transport } from "./transport.js";

/** What the link says when the connection ended under it. */
const ENDED = "the connection to the civilization ended";

/** The link as it stands: not yet dialled since made or reset; up, with the number of the dial that made it; or down, with the reason. */
type State = { readonly kind: "idle" } | { readonly kind: "up"; readonly handle: SocketHandle; readonly dialled: number } | { readonly kind: "down"; readonly message: string };

/**
 * A civilization's address, the authenticator its handshake is made with,
 * and the one connection to it, as a native side holds it for a page
 * that speaks through the proxy — an Electron main process, a Node
 * host for a webview. Every dial presents a token the authenticator
 * gives it then, so a redial never presents a token that expired.
 *
 * The rules, a socket client's, with the `Redial` the link is made
 * with:
 *
 * 1. A use while nothing has been dialled — since the link was made or
 *    reset — dials, holding the link through the dial, so uses that
 *    race wait for its one connection rather than making their own.
 * 2. A connection that is up is the one every send goes on.
 * 3. A connection that ended is down: every use is refused
 *    `connection` with the reason, and no use dials. The link goes
 *    down when the router's read loop ends — the socket closed,
 *    however it closed — and when a send finds the connection gone.
 * 4. With `never`, a link that is down stays down; `reset` puts it
 *    back to not yet dialled, and the next use dials.
 * 5. With a pause, `redial` — which the native side runs beside the
 *    link — dials at once, and dials again that long after every
 *    failed dial and every connection that ended, for as long as it
 *    runs, without backing off; a `reset` dials at once, a connection
 *    that was up closed first. While it dials it holds the link, as a
 *    use does.
 */
export class Link {
  readonly #address: string;
  readonly #authenticator: Authenticator;
  readonly #redial: Redial;
  readonly #protocol: Protocol;
  #state: State = { kind: "idle" };
  #dials = 0;
  /** The dial in flight, which every use waits behind. */
  #dialling: Promise<unknown> | undefined;
  /** Told when the link goes down from up, and at every reset: what the redial waits on. */
  #changed: Array<() => void> = [];

  /** A link to the civilization at `address`, its handshake made through `authenticator`, not yet dialled, redialling as `redial` says — `DEFAULT_PAUSE` seconds unless told. */
  constructor(address: string, authenticator: Authenticator, protocol: Protocol, redial: Redial = DEFAULT_PAUSE) {
    this.#address = address;
    this.#authenticator = authenticator;
    this.#protocol = protocol;
    this.#redial = redial;
  }

  #notify(): void {
    for (const wake of this.#changed.splice(0)) {
      wake();
    }
  }

  #change(): Promise<void> {
    return new Promise((resolve) => this.#changed.push(resolve));
  }

  /** Dial with the link held: up with the new connection, whose end takes the link down; or down with the reason, which is the refusal. */
  async #dial(): Promise<SocketHandle> {
    try {
      const { handle, run } = await dial(this.#address, this.#authenticator, this.#protocol);
      const dialled = ++this.#dials;
      this.#state = { kind: "up", handle, dialled };
      void run.then(() => {
        if (this.#state.kind === "up" && this.#state.dialled === dialled) {
          this.#state = { kind: "down", message: ENDED };
          this.#notify();
        }
      });
      return handle;
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.#state = { kind: "down", message };
      throw refused(message);
    }
  }

  /** Rule 1: dial, or wait for the dial in flight. */
  async #locked<T>(work: () => Promise<T>): Promise<T> {
    while (this.#dialling !== undefined) {
      await this.#dialling.catch(() => undefined);
    }
    const running = work();
    this.#dialling = running;
    try {
      return await running;
    } finally {
      this.#dialling = undefined;
    }
  }

  /**
   * The handle: the connection that is up; or the one dialled now,
   * when nothing has been dialled since the link was made or reset;
   * or, when the connection ended or the dial failed, the `Refusal`
   * that says so, thrown.
   */
  async handle(): Promise<SocketHandle> {
    while (this.#dialling !== undefined) {
      await this.#dialling.catch(() => undefined);
    }
    const state = this.#state;
    switch (state.kind) {
      case "up":
        return state.handle;
      case "down":
        throw refused(state.message);
      case "idle":
        return await this.#locked(() => this.#dial());
    }
  }

  /**
   * What a send came back with: its value, or its `SendError` thrown as
   * a `Refusal`. A send that found the connection gone takes the link
   * down with its reason; a scope that is not open says nothing about
   * the connection and leaves the link as it is.
   */
  async sent<T>(sending: Promise<T>): Promise<T> {
    try {
      return await sending;
    } catch (error) {
      if (!(error instanceof SendError)) {
        throw error;
      }
      const refusal = refusalOf(error);
      if (refusal.kind === "connection" && this.#state.kind === "up") {
        // The connection is done: it is closed, as on a reset, rather
        // than outliving the link's word on it.
        this.#state.handle.close();
        this.#state = { kind: "down", message: refusal.message };
        this.#notify();
      }
      throw refusal;
    }
  }

  /** How the link stands, without dialling: `dialling` while a dial holds it. */
  status(): WireStatus {
    if (this.#dialling !== undefined) {
      return { state: "dialling" };
    }
    switch (this.#state.kind) {
      case "idle":
        return { state: "idle" };
      case "up":
        return { state: "connected" };
      case "down":
        return { state: "failed", message: this.#state.message };
    }
  }

  /**
   * Put the link back to not yet dialled, whatever it was: the next use
   * dials, or — redialling — the redial dials at once. A connection
   * that was up is closed at once, which ends every scope on it, at
   * both ends.
   */
  async reset(): Promise<void> {
    while (this.#dialling !== undefined) {
      await this.#dialling.catch(() => undefined);
    }
    if (this.#state.kind === "up") {
      this.#state.handle.close();
    }
    this.#state = { kind: "idle" };
    this.#notify();
  }

  /**
   * The redial, rule 5: for the native side to run beside the link,
   * until `signal` aborts. With `never` it ends at once, having done
   * nothing.
   */
  async redial(signal?: AbortSignal): Promise<void> {
    const redial = this.#redial;
    if (redial === "never") {
      return;
    }
    const aborted = new Promise<void>((resolve) => {
      if (signal?.aborted === true) {
        resolve();
      }
      signal?.addEventListener("abort", () => resolve(), { once: true });
    });
    const stopped = (): boolean => signal?.aborted === true;
    while (!stopped()) {
      if (this.#state.kind !== "up") {
        await this.#locked(() => this.#dial()).catch(() => undefined);
      }
      // Up: wait for it to go down, or to be reset.
      let reset = false;
      while (!stopped()) {
        if (this.#state.kind === "idle") {
          reset = true;
          break;
        }
        if (this.#state.kind === "down") {
          break;
        }
        await Promise.race([this.#change(), aborted]);
      }
      if (!reset && !stopped()) {
        // Down: the pause, which a reset cuts short.
        let timer: ReturnType<typeof setTimeout> | undefined;
        await Promise.race([new Promise<void>((resolve) => (timer = setTimeout(resolve, redial * 1000))), this.#change(), aborted]);
        clearTimeout(timer);
      }
    }
  }
}

/** A connection refusal with `message`. */
function refused(message: string): Refusal {
  return { kind: "connection", message };
}

/**
 * The page's side of `wire_status`: how the app's link to the civilization
 * stands. When nothing has been dialled since the link was made or
 * reset, the app's native side dials first, so this is also how a page
 * connects; a link that is down stays down, and this never redials it.
 */
export async function status(transport: Transport): Promise<WireStatus> {
  return WireStatus.parse(await transport.invoke(WIRE_STATUS, {}));
}

/**
 * The page's side of `wire_reset`: put the link back to not yet
 * dialled, so the next use — a send, or `status` — dials. A page's one
 * way to dial again after the connection ended; every receiver the old
 * connection fed has already closed.
 */
export async function reset(transport: Transport): Promise<void> {
  await transport.invoke(WIRE_RESET, {});
}
