// A running agent container, and everything a caller can do with it.

import * as answered from "../../../../client/answered/index.js";
import type { ChannelStream } from "../../../../client/channel_stream.js";
import { OpenError, UnaryError } from "../../../../client/error.js";
import type { Scoped } from "../../../../client/scoped.js";
import type { Content } from "../../../../client/writes.js";
import type * as enqueue from "../../../../../../../shared/containers/enqueue/request/request.js";
import type * as enqueue_response from "../../../../../../../shared/containers/enqueue/response/frame.js";
import type * as exec from "../../../../../../../shared/containers/exec/request/request.js";
import type { Open } from "../../../../../../../shared/containers/terminal/open/open.js";
import type * as output from "../../../../../../../shared/containers/terminal/output.js";
import type * as usage from "../../../../../../../shared/containers/usage/response/frame.js";
import type { Error as Refusal } from "../../../../../../../shared/error.js";
import * as channel_request from "../channel_request/frame.js";
import { Exec, type ExecStream } from "./exec.js";
import { Filetree, type FiletreeStream } from "./filetree.js";
import { Read, type ReadStream } from "./read.js";
import { Transfer } from "./transfer.js";
import { WritePath } from "./write_path.js";

/** One channel request of this family, as its bytes; one that will not encode is the `request` `OpenError`. */
function opening(frame: channel_request.Frame): Uint8Array {
  try {
    return channel_request.encode(frame);
  } catch (cause) {
    throw new OpenError("request", cause);
  }
}

/** One channel request of this family, as its bytes; one that will not encode is the `request` `UnaryError`. */
function asking<R>(frame: channel_request.Frame): Uint8Array {
  try {
    return channel_request.encode(frame);
  } catch (cause) {
    throw new UnaryError<R>("request", cause);
  }
}

/**
 * The scope a run opened, held for the container's life.
 *
 * Every channel a caller may open into an agent container is a method
 * here: the tree watched, a file read or written or copied, a command
 * run, a terminal, the container's usage, the
 * queue's one verb, and the cancel. What the agent says is not: it is
 * the `ExecuteStream` `execute` handed back beside this. Each opens
 * its own channel, so several may be in flight at once. Copies share
 * the scope, and `wait` on any of them reports the same end.
 *
 * Dropping it does nothing; letting go of the run's stream cancels. A
 * handle is a way in, and sends nothing when forgotten. What holds the
 * run is its `ExecuteStream`: let go of before the run's finish, it
 * sends the run's cancel, which stops the container (see
 * `wire/cancel.ts`). So ending a run is `cancel`, letting go of its
 * stream, or the connection going. A channel's stream — a file tree, a
 * read, a command, a terminal's output — let go of before its finish
 * sends that channel's own cancel, and the run goes on.
 */
export class ExecuteHandle {
  readonly #scoped: Scoped;

  constructor(scoped: Scoped) {
    this.#scoped = scoped;
  }

  /** The scope's number, as this end minted it. */
  get scope(): number {
    return this.#scoped.scope;
  }

  /**
   * The run's end: resolves when the scope finishes as it should — a
   * cancel, or the container's own end — and throws the `WaitError`
   * of any other end, the provider's error among them. Resolves once
   * and answers the same way again after.
   *
   * It reads nothing: the main stream is the conversation, and the
   * `ExecuteStream` is its reader. This waits for that reader to reach
   * the end, so that no chunk is lost to a caller who only wanted to
   * know the run is over; a caller that wants the end and not the
   * conversation drains the stream.
   */
  wait(): Promise<void> {
    return this.#scoped.ended();
  }

  /** Cancel the run: stop the container. The channel this opens is answered with a bare finish; what follows is the scope's own finish, on `wait`. */
  cancel(): Promise<void> {
    return this.#scoped.bare(opening("cancel"));
  }

  /** Watch the container's tree: a snapshot, then every change. */
  filetree(): Promise<FiletreeStream> {
    return this.#scoped.open(opening("filetree"), Filetree);
  }

  /** Read one file out of the container, as path components from its root. */
  read(path: readonly string[]): Promise<ReadStream> {
    return this.#scoped.open(opening({ read: { path: [...path] } }), Read);
  }

  /** Run one command in the container, its output streamed (see `shared.containers.exec`). Letting go of the stream before its finish sends the channel's cancel, which kills the command. */
  exec(command: exec.Request): Promise<ExecStream> {
    return this.#scoped.open(opening({ exec: command }), Exec);
  }

  /** Start a terminal the provider holds, and answer its id (see `shared.containers.terminal.session`). */
  terminalOpen(size: Open): Promise<number> {
    return this.#scoped.unary(asking<Refusal>({ terminal_open: size }), answered.TerminalOpened);
  }

  /** Stream a held terminal's output: its scrollback, then live. Letting go of the stream before its finish sends the detach; the terminal goes on. */
  terminalAttach(id: number): Promise<ChannelStream<output.Owned, Refusal>> {
    return this.#scoped.open(opening({ terminal_attach: { id } }), answered.TerminalOutput);
  }

  /** Write bytes to a held terminal's stdin; resolves once written. */
  terminalStdin(id: number, bytes: Uint8Array): Promise<void> {
    return this.#scoped.unary(asking<Refusal>({ terminal_stdin: { id, bytes } }), answered.TerminalDone);
  }

  /** Set a held terminal's size. */
  terminalResize(id: number, cols: number, rows: number): Promise<void> {
    return this.#scoped.unary(asking<Refusal>({ terminal_resize: { id, cols, rows } }), answered.TerminalDone);
  }

  /** Kill a held terminal's shell. */
  terminalClose(id: number): Promise<void> {
    return this.#scoped.unary(asking<Refusal>({ terminal_close: { id } }), answered.TerminalDone);
  }

  /** How much memory the container is using, as the provider measures it now: the count, `unsupported`, or its error. */
  memoryUsage(): Promise<usage.Frame> {
    return this.#scoped.unary(asking<never>("memory_usage"), answered.Usage);
  }

  /** How much of its own disk the container is using, as the provider measures it now: the count, `unsupported`, or its error. */
  diskUsage(): Promise<usage.Frame> {
    return this.#scoped.unary(asking<never>("disk_usage"), answered.Usage);
  }

  /**
   * Write one file into the container, whole, from `content`'s
   * pieces; resolves when it is at the path. A piece that throws ends
   * the content with an error the provider sees, and the provider's
   * own answer is what comes back.
   */
  write(path: readonly string[], content: Content): Promise<void> {
    return this.#scoped.write((write_id) => channel_request.encode({ write: { write_id, path: [...path] } }), content, WritePath);
  }

  /**
   * Copy one file out of this container into the container under
   * `id`, at `destination`, without the bytes passing through here;
   * resolves when it is at the destination. The caller must be
   * running, or connected to, both containers, or the provider
   * refuses.
   */
  transfer(path: readonly string[], id: string, destination: readonly string[]): Promise<void> {
    return this.#scoped.unary(asking<Refusal>({ transfer: { path: [...path], id, destination: [...destination] } }), Transfer);
  }

  /**
   * A batch of messages for the agent, in order — starting a loop when
   * none runs, queued when one does — answered with its fate, every
   * message's alike, whenever that is known, which may be long after
   * the ask; nothing times it out. What the agent says arrives on the
   * scope's main stream. A caller that sends the next only once this
   * is answered has its messages taken in the order it sent them.
   *
   * The request is whole: its `index` among the scope's enqueues, and
   * its item — a batch of chat messages, or one structured decision,
   * which starts a run of its own or joins an open one a decision
   * started, and waits for any other run to end.
   */
  enqueue(request: enqueue.Request): Promise<enqueue_response.Frame> {
    return this.#scoped.unary(asking<never>({ enqueue: request }), answered.Enqueue);
  }
}
