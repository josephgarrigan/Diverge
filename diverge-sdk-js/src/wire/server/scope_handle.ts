// One scope, and everything a server does inside it.

import { receiver, type Ended, type Outbox, type Window } from "../credit.js";
import type { Receiver } from "../client/receiver.js";
import { encodeServerFrame, type ServerFrame } from "../frame/server.js";
import { Channel } from "./channel.js";
import type { Minter, Notice } from "./notice.js";
import type { Hook } from "./verdict.js";

/**
 * A scope a client opened, and the means to answer it: what a
 * `Session` yields, beside the request that opened it. The scope is
 * open from the moment this exists — the request has arrived, and the
 * session already knows where to put what follows it.
 *
 * This is the half that writes. A session reads a connection and hands
 * out scopes; everything a server SAYS is said through one of these.
 * Every method may be called from several tasks at once: a
 * two-directional endpoint relays responses while it answers the
 * channels the client opens, on one handle.
 *
 * # Letting go of it ends the scope
 *
 * `close` is the Rust's drop, and every handler calls it, or
 * `sendResponseFinish`, before it lets go: it closes the inbox, tells
 * the session, and — for a scope not yet finished — sends the scope's
 * finish, since a stream ends at its finish frame and nowhere else. A
 * handle let go of without either keeps its scope open for the
 * connection's life, as nothing in this language runs on its own when
 * an object is dropped.
 *
 * # A scope the client cancelled
 *
 * The rules, which are `../cancel.ts`'s rules 3 to 7 as a handler
 * meets them:
 *
 * 3. No room. A cancel is not one of the channel requests
 *    `recvChannelRequest` yields, and is acted on however many of
 *    those are unread.
 * 4. Acted on where it arrives. The session ends the scope's windows,
 *    or the one channel's, and sends the finish of what was cancelled.
 *    From then on: `over` resolves, or `cancelled` does for the
 *    channel; `recvChannelRequest` yields `undefined`; every send on
 *    what was cancelled returns at once and sends nothing, one that
 *    was waiting for room included; a channel request opens a channel
 *    that ends at once.
 * 5. Nothing for what is over. The handler's own `sendResponseFinish`,
 *    a responder's `sendChannelResponseFinish` and `close` each send
 *    nothing for what was cancelled: one finish is sent, by whichever
 *    of the two ended it first.
 * 6. Sent on letting go. Not from this end — see rule 7.
 * 7. One way. A `Channel` this end opened has no cancel: letting go of
 *    one sends nothing, and the client's answer on it is discarded
 *    where it lands.
 *
 * Made by a `Session` and by nothing else: a scope exists because a
 * client asked for one.
 */
export class ScopeHandle {
  /** The scope's number, chosen by the CLIENT. */
  readonly scope: number;
  /** The channels the client opens inside this scope: whole frames, the channel number in each header the CLIENT's. */
  readonly #requests: Receiver<Uint8Array>;
  /** This end's room for responses in the scope. */
  readonly #responses: Window;
  /** This end's room for channel requests in the scope. */
  readonly #asked: Window;
  /** This end's room on each channel the client opened, as the session hands them over, by the client's number. */
  readonly #answers: Map<number, Window>;
  readonly #minter: Minter;
  readonly #notice: Notice;
  readonly #outbox: Outbox;
  /** Who is told the scope's verdict, once, if anyone is. */
  #verdict: Hook | undefined;
  /** Whether `sendResponseFinish` has run. */
  #finished = false;
  /** Whether `close` has run. */
  #closed = false;

  constructor(
    scope: number,
    requests: Receiver<Uint8Array>,
    windows: { readonly responses: Window; readonly asked: Window; readonly answers: Map<number, Window> },
    minter: Minter,
    notice: Notice,
  ) {
    this.scope = scope;
    this.#requests = requests;
    this.#responses = windows.responses;
    this.#asked = windows.asked;
    this.#answers = windows.answers;
    this.#minter = minter;
    this.#notice = notice;
    this.#outbox = notice.outbox;
  }

  /** The hook, taken out to be told: whoever comes first tells it. */
  #tell(verdict: Parameters<Hook>[0]): void {
    const hook = this.#verdict;
    this.#verdict = undefined;
    hook?.(verdict);
  }

  /** Have `hook` told this scope's verdict: whichever comes first of `allowed`, the first response, and the scope ending with none. A second hook replaces the first, untold. */
  onVerdict(hook: Hook): void {
    this.#verdict = hook;
  }

  /** Say the request was let through, before any answer: for a scope whose first response is long in coming. */
  allowed(): void {
    this.#tell({ kind: "allowed" });
  }

  /**
   * Take the next channel the client opened inside this scope: whole
   * frames, header included, since the channel number in it is the
   * CLIENT's and is what an answer has to quote.
   *
   * `undefined` when the client will open no more — the scope was
   * cancelled, finished, or its connection is gone — whatever is still
   * queued. A cancel itself is never among what this yields: the
   * session acts on one where it arrives, so a handler learns of it
   * here, as `undefined`, and from `over`.
   */
  async recvChannelRequest(): Promise<Uint8Array | undefined> {
    if (this.#responses.ended() !== undefined) {
      return undefined;
    }
    return await this.#requests.next();
  }

  /** Resolves once the scope is over, with why: the client cancelled it, it finished, or its connection ended. From then on every send on the scope returns at once and sends nothing. */
  over(): Promise<Ended> {
    return this.#responses.over();
  }

  /** Why the scope is over, once it is; `undefined` while it is open. */
  ended(): Ended | undefined {
    return this.#responses.ended();
  }

  /**
   * Resolves once this end's answer on the client's channel `channel`
   * is over before its own finish: the client cancelled that channel,
   * or the scope is over. A channel the client never opened, or one
   * already answered, resolves at once.
   */
  async cancelled(channel: number): Promise<void> {
    const window = this.#answers.get(channel);
    if (window !== undefined) {
      await window.over();
    }
  }

  /**
   * Answer, on the scope's own stream. Any number of these, then
   * exactly one `sendResponseFinish`. Without room this waits (see
   * `../credit.ts`); with no scope, it is nothing. The payload is
   * written as given, tag and all.
   */
  async sendResponse(payload: Uint8Array): Promise<void> {
    this.#tell({ kind: "response", payload });
    if ((await this.#responses.take()) !== undefined) {
      return;
    }
    this.#send({ kind: "response", scope: this.scope, payload });
  }

  /**
   * End the scope: one frame, and everything belonging to it is over —
   * the answer, and every channel either side opened inside it. Once,
   * and last: the finish is the last thing a handler does, after
   * everything it started has been joined or told.
   *
   * The inbox closes first, so the number reads as free from the
   * moment the client could act on the finish and reuse it. A scope the
   * client cancelled was finished where the cancel arrived, by the
   * session, and nothing is sent.
   */
  async sendResponseFinish(): Promise<void> {
    this.#tell({ kind: "nothing" });
    this.#requests.close();
    this.#finished = true;
    // Ending the responses here settles, with a cancel arriving at
    // this moment, which of the two sends the finish.
    if (!this.#responses.end("scope") && this.#responses.ended() === "cancelled") {
      this.#answers.clear();
      return;
    }
    this.#asked.end("scope");
    this.#answers.clear();
    this.#notice.closed();
    this.#send({ kind: "response_finish", scope: this.scope });
  }

  /**
   * Open a channel inside this scope, and send the request that opens
   * it: comes back with the number and the receiver the client's answer
   * arrives on. It waits for the scope's room for one channel request;
   * a scope that is over answers nothing, with a channel that ends at
   * once. The registration goes first, before the frame reaches the
   * connection, so it is in place before the client could answer.
   */
  async sendChannelRequest(payload: Uint8Array): Promise<Channel> {
    if ((await this.#asked.take()) !== undefined) {
      const ended = receiver(this.#outbox, this.scope, 0, false);
      ended.close();
      return new Channel(0, ended);
    }
    const channel = this.#minter.mint();
    const responseReceiver = receiver(this.#outbox, this.scope, channel, false);
    this.#notice.register(channel, responseReceiver);
    this.#send({ kind: "channel_request", scope: this.scope, channel, payload });
    return new Channel(channel, responseReceiver);
  }

  /**
   * Answer, on a channel the client opened: any number of these,
   * including none, then exactly one `sendChannelResponseFinish`. The
   * channel is quoted from the client's request, in the CLIENT's
   * numbering. One the client never opened, already answered, or
   * cancelled is nothing.
   */
  async sendChannelResponse(channel: number, payload: Uint8Array): Promise<void> {
    const window = this.#answers.get(channel);
    if (window === undefined || (await window.take()) !== undefined) {
      return;
    }
    this.#send({ kind: "channel_response", scope: this.scope, channel, payload });
  }

  /**
   * End an answer on a channel the client opened: one frame, and the
   * channel is over. Send it even for an answer that carried nothing.
   * A channel the client cancelled, and every channel of a scope it
   * cancelled, was finished where the cancel arrived, by the session:
   * this sends nothing for it.
   */
  async sendChannelResponseFinish(channel: number): Promise<void> {
    const window = this.#answers.get(channel);
    this.#answers.delete(channel);
    // Ending the window here settles, with a cancel arriving at this
    // moment, which of the two sends the channel's finish.
    if (this.#responses.ended() === "cancelled" || (window !== undefined && !window.end("scope") && window.ended() === "cancelled")) {
      return;
    }
    this.#notice.answered(channel);
    this.#send({ kind: "channel_response_finish", scope: this.scope, channel });
  }

  /** Whether the client took every response sent on the scope: `true` once the response stream has all its room again, `false` once the scope is over (`Window.ready`). */
  responseTaken(): Promise<boolean> {
    return this.#responses.ready();
  }

  /**
   * Let go of the scope — the Rust's drop. The hook is told `nothing`
   * if it was told nothing yet; the inbox closes and the session is
   * told; and a scope not finished is finished here, since the client
   * would otherwise keep it, and wait on it, for the connection's life
   * — unless the client cancelled it, which the session finished. A
   * second call is nothing.
   */
  close(): void {
    if (this.#closed) {
      return;
    }
    this.#closed = true;
    this.#tell({ kind: "nothing" });
    this.#requests.close();
    const finish = !this.#finished && (this.#responses.end("scope") || this.#responses.ended() !== "cancelled");
    this.#notice.closed();
    if (finish) {
      this.#notice.write(encodeServerFrame({ kind: "response_finish", scope: this.scope }));
    }
  }

  /** One frame out; a frame of a scope the client cancelled is not written, since the session has finished it. */
  #send(frame: ServerFrame): void {
    if (this.#responses.ended() === "cancelled") {
      return;
    }
    this.#notice.write(encodeServerFrame(frame));
  }
}
