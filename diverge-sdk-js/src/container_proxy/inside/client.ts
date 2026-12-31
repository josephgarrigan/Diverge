// The client: the proxy, from the inside.

import {
  CallToolResultSchema,
  ListResourcesResultSchema,
  ListToolsResultSchema,
  ReadResourceResultSchema,
} from "@modelcontextprotocol/core";
import type { z } from "zod";
import type { Handle } from "../../wire/client/handle.js";
import type * as call_tool from "../../shared/mcp/call_tool/request/request.js";
import type * as list_resources from "../../shared/mcp/list_resources/request/request.js";
import type * as list_tools from "../../shared/mcp/list_tools/request/request.js";
import type * as read_resource from "../../shared/mcp/read_resource/request/request.js";
import { autonomous } from "./autonomous.js";
import { dialCivilization } from "./civilization.js";
import { Error } from "./error.js";
import { mcpUrl } from "./mcp.js";
import { McpPeer } from "./mcp_peer.js";
import * as rmcp from "../../shared/mcp/rmcp.js";
import { written } from "../../wire/encode.js";
import { postgresAddress, postgresUrl, postgresUrlAs, type Address, type Scope } from "./postgres.js";

/**
 * The proxy beside the container, as one client.
 *
 * Made without a connection and held for the program's life; every
 * feature the proxy carries is a method here — MCP, the civilization,
 * Postgres, and an agent container's run of its own. MCP opens its session the first time it is used; the
 * civilization is a WebSocket the program dials when it asks, and holds as a
 * handle; Postgres is the program's own driver dialing the URL the
 * client names. There is nothing to connect: `close` ends the MCP
 * session, where the Rust's ends when the client is dropped.
 */
export class Client {
  /** The MCP session with the proxy's server at `/mcp`, made by the first MCP method that needs it. */
  #mcp: Promise<McpPeer> | undefined;

  /** The client. No I/O happens here. */
  constructor() {
    this.#mcp = undefined;
  }

  /**
   * The MCP session, dialed and initialized on first use. Concurrent
   * first callers wait for the one dial; a dial that failed leaves
   * nothing behind, so the next call tries again. The session answers
   * the server's requests with refusals and ignores its
   * notifications, and announces this package as the client.
   */
  #session(): Promise<McpPeer> {
    if (this.#mcp === undefined) {
      const dial = McpPeer.connect(mcpUrl());
      this.#mcp = dial;
      dial.catch(() => {
        if (this.#mcp === dial) {
          this.#mcp = undefined;
        }
      });
    }
    return this.#mcp;
  }

  /**
   * One exchange on the session, its result read by `schema`. `params`
   * is what rmcp's request writes as its `params`, which every request
   * of the four has: a list with none is `{}`, as rmcp's
   * `RequestOptionalParam` writes it.
   */
  async #exchange<S extends z.ZodType>(method: string, params: unknown, schema: S): Promise<z.output<S>> {
    const result = await (await this.#session()).request(method, params);
    const parsed = schema.safeParse(result);
    if (!parsed.success) {
      throw new Error("mcp_service", parsed.error);
    }
    return parsed.data;
  }

  /** What tools there are. No params asks for the first page. */
  mcpListTools(params?: list_tools.Request): Promise<z.infer<typeof ListToolsResultSchema>> {
    return this.#exchange("tools/list", written(rmcp.PaginatedRequestParamsSchema, params ?? {}), ListToolsResultSchema);
  }

  /** What resources there are. No params asks for the first page. */
  mcpListResources(params?: list_resources.Request): Promise<z.infer<typeof ListResourcesResultSchema>> {
    return this.#exchange("resources/list", written(rmcp.PaginatedRequestParamsSchema, params ?? {}), ListResourcesResultSchema);
  }

  /**
   * Run one tool. A tool that failed — the caller's server refused it,
   * or the caller could not serve the call at all — comes back as a
   * result with `isError` set and the failure as its text; the proxy
   * turns every such failure into one. A rejection here is the MCP link
   * itself failing, and nothing else.
   */
  mcpCallTool(params: call_tool.Request): Promise<z.infer<typeof CallToolResultSchema>> {
    return this.#exchange("tools/call", written(rmcp.CallToolRequestParamsSchema, params), CallToolResultSchema);
  }

  /** Read one resource, by URI. */
  mcpReadResource(params: read_resource.Request): Promise<z.infer<typeof ReadResourceResultSchema>> {
    return this.#exchange("resources/read", written(rmcp.ReadResourceRequestParamsSchema, params), ReadResourceResultSchema);
  }

  /** The MCP session itself, for whatever the four methods do not cover. Dials the session if none exists yet. */
  mcpPeer(): Promise<McpPeer> {
    return this.#session();
  }

  /**
   * Dial the civilization through the proxy, and hold the connection: a
   * `Handle` of the civilization protocol's own wire, served as the
   * container's own, each request put to its template's authorizer. See
   * `dialCivilization`. A program may dial more than once; each connection is
   * its own, with scopes of its own.
   */
  civilization(): Promise<Handle> {
    return dialCivilization();
  }

  /** Where to point the Postgres driver for one of the container's scopes: the proxy's pgwire listener for it on the container's loopback. See `postgresAddress`. */
  postgresAddress(scope: Scope): Address {
    return postgresAddress(scope);
  }

  /** The whole URL of one of the container's scopes as its owner, for a driver that takes one. See `postgresUrl`. */
  postgresUrl(scope: Scope): string {
    return postgresUrl(scope);
  }

  /** The whole URL of one of the container's scopes as a role. See `postgresUrlAs`. */
  postgresUrlAs(scope: Scope, role: string): string {
    return postgresUrlAs(scope, role);
  }

  /**
   * Ask the proxy for a run of the program's own: `POST /autonomous`,
   * with no body, an agent container's alone. Resolves on any `2xx`;
   * rejects with `Error` of kind `autonomous` where the request could
   * not be carried, and `autonomous_refused`, with the status, where
   * the proxy answered anything else. The rules, which are the
   * proxy's:
   *
   * 1. **`204`: a run will begin.** At once where no run is in
   *    progress; where one is, right after it ends. Asks made while
   *    one run is in progress are one more run, not one each.
   * 2. **The run is the proxy's to post**: `/run` with
   *    `{"type":"autonomous"}`, the agent `active` before its first
   *    chunk and `inactive` after its last, as every run.
   * 3. **Messages join it**, enqueued onto it as onto a chat run; a
   *    structured decision waits for it to end, as for any run but one
   *    a decision started.
   * 4. **A structured decision the proxy holds goes first** where both
   *    are waiting for the agent to be inactive.
   * 5. **`404` in a tool container**, which runs no loop.
   */
  autonomous(): Promise<void> {
    return autonomous();
  }

  /** End the MCP session, if one was made: what letting go of the Rust's client does. The next MCP method dials a new one. */
  async close(): Promise<void> {
    const session = this.#mcp;
    this.#mcp = undefined;
    if (session !== undefined) {
      await session.then((peer) => peer.close(), () => undefined);
    }
  }
}
