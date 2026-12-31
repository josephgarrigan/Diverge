// A running tool container, and everything a caller can do with it.

import type { z } from "zod";
import type {
  CallToolResultSchema,
  ListResourcesResultSchema,
  ListToolsResultSchema,
  ReadResourceResultSchema,
} from "@modelcontextprotocol/core";
import * as answered from "../../../../client/answered/index.js";
import type { ChannelStream } from "../../../../client/channel_stream.js";
import { OpenError, UnaryError } from "../../../../client/error.js";
import type { Scoped } from "../../../../client/scoped.js";
import type { Content } from "../../../../client/writes.js";
import type * as authorizer_request from "../../../../../../../shared/containers/authorizer/request/request.js";
import type { Answer } from "../../../../../../../shared/containers/authorizer/response/answer.js";
import type * as exec from "../../../../../../../shared/containers/exec/request/request.js";
import type * as frontend_output from "../../../../../../../shared/containers/frontend/output/frame.js";
import type { Head } from "../../../../../../../shared/containers/frontend/request/head.js";
import type { Open } from "../../../../../../../shared/containers/terminal/open/open.js";
import type * as output from "../../../../../../../shared/containers/terminal/output.js";
import type * as usage from "../../../../../../../shared/containers/usage/response/frame.js";
import type { Error as Refusal } from "../../../../../../../shared/error.js";
import type { Caller } from "../../../../../../../shared/mcp/attestation/caller.js";
import type { ErrorData } from "../../../../../../../shared/mcp/error_data.js";
import type { Notification } from "../../../../../../../shared/mcp/notifications/response/notification.js";
import type { PaginatedRequestParamsSchema, CallToolRequestParamsSchema, ReadResourceRequestParamsSchema } from "@modelcontextprotocol/core";
import * as channel_request from "../channel_request/frame.js";
import { Exec, type ExecStream } from "./exec.js";
import { Filetree, type FiletreeStream } from "./filetree.js";
import { Read, type ReadStream } from "./read.js";
import { Transfer } from "./transfer.js";
import { WritePath } from "./write_path.js";

/** The servers' notifications, for as long as the channel lives. */
export type McpNotificationsStream = ChannelStream<Notification | null, ErrorData>;

/** A channel request of this family as its bytes; one that will not encode is the `request` `OpenError`. */
function opening(frame: channel_request.Frame): Uint8Array {
  try {
    return channel_request.encode(frame);
  } catch (cause) {
    throw new OpenError("request", cause);
  }
}

/** A channel request of this family as its bytes; one that will not encode is the `request` `UnaryError`. */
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
 * Every channel a caller may open into a tool container is a method
 * here: the tree watched, a file read or written, the five MCP
 * exchanges into the server the container runs, its frontend and its
 * API, a command, a terminal, and the cancel. What the proxy says of
 * the container's activity is not: it is the `ExecuteStream`
 * `execute` handed back beside this. Each opens its own channel, so
 * several may be in flight at once; any number of references share
 * the scope, and `ended` on any reports the same end.
 *
 * Letting go of it sends nothing. What holds the run is its
 * `ExecuteStream`: let go of before the run's finish, it sends the
 * run's cancel. So ending a run is `cancel`, letting go of its
 * stream, or the connection going. A channel's stream — a file tree,
 * a read, a command, a terminal's output, a frontend or API request, a
 * stream of notifications — let go of before its finish sends that
 * channel's own cancel, and the run goes on.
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
   * cancel, or the container's own end — and throws the `WaitError`,
   * the provider's error among its kinds, when it ended otherwise.
   * Resolves once and answers the same way again after. It reads
   * nothing: the `ExecuteStream` is the main stream's reader, and this
   * waits for it to reach the end; a caller that wants the end and not
   * the activity drains the stream.
   */
  ended(): Promise<void> {
    return this.#scoped.ended();
  }

  /** Cancel the run: stop the container. The channel this opens is answered with a bare finish; what follows is the scope's own finish, on `ended`. */
  cancel(): Promise<void> {
    return this.#scoped.bare(opening("cancel"));
  }

  /** Watch the container's tree: a snapshot, then every change. */
  filetree(): Promise<FiletreeStream> {
    return this.#scoped.open(opening("filetree"), Filetree);
  }

  /** Read one file out of the container, as path components from its root. */
  read(path: string[]): Promise<ReadStream> {
    return this.#scoped.open(opening({ read: { path } }), Read);
  }

  /** Run one command in the container, its output streamed. Letting go of the stream before its finish sends the channel's cancel, which kills the command. */
  exec(command: exec.Request): Promise<ExecStream> {
    return this.#scoped.open(opening({ exec: command }), Exec);
  }

  /** Start a terminal the provider holds, and answer its id. */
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
   * One request to the program's frontend: `head`, and `body`, which
   * the provider asks for by the write id this mints. The answer
   * streams — a head, then the body's pieces — and the id comes back
   * beside it for `forget` once the answer is read: a body the
   * provider never asked for is otherwise kept until the scope ends.
   */
  frontend(head: Head, body: Content): Promise<[ChannelStream<frontend_output.Owned, Refusal>, number]> {
    return this.#scoped.openWriting((write_id) => opening({ frontend: { write_id, ...head, headers: head.headers ?? [] } }), body, answered.FrontendOutput);
  }

  /** One request to the program's API, as `frontend` makes one to its frontend: its own door, the same form. */
  api(head: Head, body: Content): Promise<[ChannelStream<frontend_output.Owned, Refusal>, number]> {
    return this.#scoped.openWriting((write_id) => opening({ api: { write_id, ...head, headers: head.headers ?? [] } }), body, answered.ApiOutput);
  }

  /** Take back a body `frontend` or `api` kept, asked for or not. */
  forget(writeId: number): void {
    this.#scoped.forget(writeId);
  }

  /**
   * Write one file into the container, whole, from `content`; resolves
   * when it is at the path. A piece that throws ends the content with
   * an error the provider sees, and the provider's own answer is what
   * comes back.
   */
  write(path: string[], content: Content): Promise<void> {
    return this.#scoped.write((write_id) => asking<Refusal>({ write: { write_id, path } }), content, WritePath);
  }

  /**
   * Copy one file out of this container into the container under
   * `id`, at `destination`, without the bytes passing through here;
   * resolves when it is at the destination. The caller must be
   * running, or connected to, both containers, or the provider
   * refuses.
   */
  transfer(path: string[], id: string, destination: string[]): Promise<void> {
    return this.#scoped.unary(asking<Refusal>({ transfer: { path, id, destination } }), Transfer);
  }

  /** `tools/list`, in `session`'s MCP session. */
  listTools(session: Caller, params: z.infer<typeof PaginatedRequestParamsSchema> | null): Promise<z.infer<typeof ListToolsResultSchema>> {
    return this.#scoped.unary(asking<ErrorData>({ mcp_list_tools: { session, request: params } }), answered.McpListTools);
  }

  /** `resources/list`, in `session`'s MCP session. */
  listResources(session: Caller, params: z.infer<typeof PaginatedRequestParamsSchema> | null): Promise<z.infer<typeof ListResourcesResultSchema>> {
    return this.#scoped.unary(asking<ErrorData>({ mcp_list_resources: { session, request: params } }), answered.McpListResources);
  }

  /** `tools/call`, in `session`'s MCP session. */
  callTool(session: Caller, params: z.infer<typeof CallToolRequestParamsSchema>): Promise<z.infer<typeof CallToolResultSchema>> {
    return this.#scoped.unary(asking<ErrorData>({ mcp_call_tool: { session, request: params } }), answered.McpCallTool);
  }

  /** Ask the program whether a request is authorized. Resolves once it has answered, however long that takes; why it gave no answer is the `refused` `UnaryError`. */
  authorize(request: authorizer_request.Request): Promise<Answer> {
    return this.#scoped.unary(asking<Refusal>({ authorizer: request }), answered.Authorizer);
  }

  /** `resources/read`, in `session`'s MCP session. */
  readResource(session: Caller, params: z.infer<typeof ReadResourceRequestParamsSchema>): Promise<z.infer<typeof ReadResourceResultSchema>> {
    return this.#scoped.unary(asking<ErrorData>({ mcp_read_resource: { session, request: params } }), answered.McpReadResource);
  }

  /** The server's notifications in `session`'s MCP session, for as long as the channel lives. Letting go of the stream before its finish sends the channel's cancel. */
  notifications(session: Caller): Promise<McpNotificationsStream> {
    return this.#scoped.open(opening({ mcp_notifications: { session, request: null } }), answered.McpNotifications);
  }

  /** Close `session`'s MCP session: the container's server forgets it. Closing one never opened is no error. */
  closeSession(session: Caller): Promise<void> {
    return this.#scoped.unary(asking<ErrorData>({ mcp_close_session: { session, request: null } }), answered.McpCloseSession);
  }
}
