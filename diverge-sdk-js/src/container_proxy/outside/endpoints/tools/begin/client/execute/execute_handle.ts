// The begin scope, held for the connection's life.

import type { z } from "zod";
import type {
  CallToolResultSchema,
  ListResourcesResultSchema,
  ListToolsResultSchema,
  ReadResourceResultSchema,
} from "@modelcontextprotocol/core";
import type { Handle } from "../../../../../../../wire/client/handle.js";
import { ChannelStream } from "../../../../../../../provider/endpoints/containers/client/channel_stream.js";
import { OpenError } from "../../../../../../../provider/endpoints/containers/client/error.js";
import { unary } from "../../../../../../../provider/endpoints/containers/client/unary.js";
import * as civilization_client from "../../../../../../../shared/containers/civilization/client/frame.js";
import type { Caller } from "../../../../../../../shared/mcp/attestation/caller.js";
import type * as call_tool from "../../../../../../../shared/mcp/call_tool/request/request.js";
import * as call_tool_response from "../../../../../../../shared/mcp/call_tool/response/frame.js";
import * as close_session_response from "../../../../../../../shared/mcp/close_session/response/frame.js";
import type { ErrorData } from "../../../../../../../shared/mcp/error_data.js";
import type * as list_resources from "../../../../../../../shared/mcp/list_resources/request/request.js";
import * as list_resources_response from "../../../../../../../shared/mcp/list_resources/response/frame.js";
import type * as list_tools from "../../../../../../../shared/mcp/list_tools/request/request.js";
import * as list_tools_response from "../../../../../../../shared/mcp/list_tools/response/frame.js";
import type { Notification } from "../../../../../../../shared/mcp/notifications/response/notification.js";
import * as notifications_response from "../../../../../../../shared/mcp/notifications/response/frame.js";
import type * as read_resource from "../../../../../../../shared/mcp/read_resource/request/request.js";
import * as read_resource_response from "../../../../../../../shared/mcp/read_resource/response/frame.js";
import type { Sessioned } from "../../../../../../../shared/mcp/session.js";
import * as channel_request from "../channel_request/frame.js";

/**
 * The begin scope a tool container's server holds.
 *
 * Every channel the server may open on it is a method here — the five
 * MCP exchanges into the container's server, the close of a caller's
 * MCP session, the server's half of a database connection and of a
 * civilization connection — and so is answering a channel the proxy opened,
 * by the proxy's own channel number. Copies share the scope, which is
 * how a connector's exchanges ride the runner's begin.
 *
 * Every MCP exchange's refusal — the container's server's error, whole
 * — is the `refused` `UnaryError` carrying it.
 *
 * Letting go of it does nothing: no frame is sent. The scope is the
 * connection's life, and the connection ends when the container does.
 */
export class ExecuteHandle {
  readonly #handle: Handle;
  readonly #scope: number;

  constructor(handle: Handle, scope: number) {
    this.#handle = handle;
    this.#scope = scope;
  }

  /** The scope's number, as this end minted it. */
  get scope(): number {
    return this.#scope;
  }

  /** What tools the container's server has. */
  listTools(request: Sessioned<list_tools.Request>): Promise<z.infer<typeof ListToolsResultSchema>> {
    return unary(this.#handle, this.#scope, channel_request.encode({ mcp_list_tools: request }), (payload) => {
      const frame = list_tools_response.decode(payload);
      return "error" in frame ? { refusal: frame.error } : { item: frame.result };
    });
  }

  /** What resources it has. */
  listResources(request: Sessioned<list_resources.Request>): Promise<z.infer<typeof ListResourcesResultSchema>> {
    return unary(this.#handle, this.#scope, channel_request.encode({ mcp_list_resources: request }), (payload) => {
      const frame = list_resources_response.decode(payload);
      return "error" in frame ? { refusal: frame.error } : { item: frame.result };
    });
  }

  /** Run one of its tools. */
  callTool(request: Sessioned<call_tool.Request>): Promise<z.infer<typeof CallToolResultSchema>> {
    return unary(this.#handle, this.#scope, channel_request.encode({ mcp_call_tool: request }), (payload) => {
      const frame = call_tool_response.decode(payload);
      return "error" in frame ? { refusal: frame.error } : { item: frame.result };
    });
  }

  /** Read one of its resources. */
  readResource(request: Sessioned<read_resource.Request>): Promise<z.infer<typeof ReadResourceResultSchema>> {
    return unary(this.#handle, this.#scope, channel_request.encode({ mcp_read_resource: request }), (payload) => {
      const frame = read_resource_response.decode(payload);
      return "error" in frame ? { refusal: frame.error } : { item: frame.result };
    });
  }

  /**
   * Everything it says on its own account on `session`'s MCP session,
   * for as long as the channel lives. Letting go of the stream before
   * its finish sends the channel's own cancel.
   */
  async notifications(session: Caller): Promise<ChannelStream<Notification, ErrorData>> {
    const channel = await this.#open(channel_request.encode({ mcp_notifications: { session, request: null } }));
    return new ChannelStream<Notification, ErrorData>(channel.responseReceiver, (payload) => {
      const frame = notifications_response.decode(payload);
      return "error" in frame ? { refusal: frame.error } : { item: frame.notification };
    });
  }

  /**
   * Close `session`'s MCP session: resolves once the proxy has removed
   * it, or found none open, which is closed all the same. The proxy's
   * error is the `refused` `UnaryError`.
   */
  async closeSession(session: Caller): Promise<void> {
    await unary<null, ErrorData>(this.#handle, this.#scope, channel_request.encode({ mcp_close_session: { session, request: null } }), (payload) => {
      const frame = close_session_response.decode(payload);
      return frame === "closed" ? { item: null } : { refusal: frame.error };
    });
  }

  /**
   * The server's half of a civilization connection the proxy announced,
   * quoting the id the proxy minted: what comes back is every client
   * frame the program sent on it, until the finish, which is the
   * program's socket ended. See `shared.containers.civilization`.
   */
  async civilization(connectionId: number): Promise<ChannelStream<civilization_client.Owned, never>> {
    const channel = await this.#open(channel_request.encode({ civilization: { connection_id: connectionId } }));
    return new ChannelStream<civilization_client.Owned, never>(channel.responseReceiver, (payload) => ({ item: civilization_client.decode(payload) }));
  }

  /**
   * The server's half of a database connection the proxy announced,
   * quoting the id the proxy minted: what comes back is everything the
   * container's driver wrote, until the finish.
   */
  async postgres(connectionId: number): Promise<ChannelStream<Uint8Array, never>> {
    const channel = await this.#open(channel_request.encode({ postgres: { connection_id: connectionId } }));
    return new ChannelStream<Uint8Array, never>(channel.responseReceiver, (payload) => ({ item: payload }));
  }

  /** One answer on a channel the proxy opened, by its number. */
  respond(channel: number, payload: Uint8Array): Promise<void> {
    return this.#handle.sendChannelResponse(this.#scope, channel, payload);
  }

  /** The end of the answers on a channel the proxy opened. */
  finish(channel: number): Promise<void> {
    return this.#handle.sendChannelResponseFinish(this.#scope, channel);
  }

  async #open(payload: Uint8Array) {
    try {
      return await this.#handle.sendChannelRequest(this.#scope, payload);
    } catch (cause) {
      throw new OpenError("send", cause);
    }
  }
}
