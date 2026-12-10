// The MCP session with the proxy's server, over Streamable HTTP.
//
// The Rust's client is rmcp's; this package depends on no MCP client,
// only on MCP's own schemas, so the session is spoken here with
// `fetch` alone — the part of MCP's Streamable HTTP transport a
// program needs to ask the proxy things, and no more.

import { InitializeResultSchema } from "@modelcontextprotocol/core";
import type { z } from "zod";
import { Error } from "./error.js";

/** The MCP revision this end speaks first: rmcp's latest, as the Rust client offers it. */
export const MCP_PROTOCOL_VERSION = "2025-11-25";

/** How this end names itself in `initialize`: the package, not the transport. */
const CLIENT_INFO = { name: "diverge", version: "1.0.3" } as const;

/** What `initialize` answered: the server's revision, capabilities and name. */
export type Initialized = z.infer<typeof InitializeResultSchema>;

/** One JSON-RPC message as it arrives, read only as far as routing it needs. */
interface Message {
  readonly jsonrpc?: unknown;
  readonly id?: unknown;
  readonly method?: unknown;
  readonly result?: unknown;
  readonly error?: unknown;
}

/**
 * One MCP session with the proxy's server: initialized on `connect`,
 * then any number of requests and notifications, each one `POST`.
 * The rules, the transport's:
 *
 * 1. Every `POST` carries `Accept: application/json, text/event-stream`;
 *    after `initialize`, the session's `Mcp-Session-Id` where the
 *    server gave one, and the negotiated `MCP-Protocol-Version`.
 * 2. A request's answer is the JSON-RPC response with its id: the body
 *    itself when the server answers `application/json`, or the event
 *    of a `text/event-stream` body that carries it, read until it
 *    arrives.
 * 3. On such a stream, a notification of the server's is ignored, and
 *    a request of the server's is answered with JSON-RPC's
 *    method-not-found: this client declares no capability, so it
 *    serves nothing — rmcp's default handler, which the Rust client
 *    keeps.
 * 4. A JSON-RPC error answering a request is the `mcp_service` error,
 *    the error object its cause; so is a status other than `2xx`, a
 *    body that is not JSON-RPC, and a stream that ends unanswered.
 * 5. `close` ends the session with a `DELETE`, as the transport's
 *    client does when it is dropped.
 */
export class McpPeer {
  readonly #url: string;
  #session: string | undefined;
  #protocol: string | undefined;
  #next = 0;
  #initialized: Initialized | undefined;

  private constructor(url: string) {
    this.#url = url;
  }

  /**
   * Dial the server at `url` and initialize the session: `initialize`,
   * its answer, and `notifications/initialized`. Any failure is
   * `mcp_connect`, and leaves nothing behind.
   */
  static async connect(url: string): Promise<McpPeer> {
    const peer = new McpPeer(url);
    try {
      const result = InitializeResultSchema.parse(
        await peer.request("initialize", {
          protocolVersion: MCP_PROTOCOL_VERSION,
          capabilities: {},
          clientInfo: CLIENT_INFO,
        }),
      );
      peer.#initialized = result;
      peer.#protocol = result.protocolVersion;
      await peer.notify("notifications/initialized");
    } catch (cause) {
      throw new Error("mcp_connect", cause);
    }
    return peer;
  }

  /** What the server answered to `initialize`. */
  get initialized(): Initialized | undefined {
    return this.#initialized;
  }

  /** One request, and its result: rules 2 to 4. */
  async request(method: string, params?: unknown): Promise<unknown> {
    const id = this.#next++;
    const response = await this.#post(params === undefined ? { jsonrpc: "2.0", id, method } : { jsonrpc: "2.0", id, method, params });
    const kind = response.headers.get("content-type") ?? "";
    const answer = kind.includes("text/event-stream") ? await this.#stream(response, id) : this.#find(await this.#json(response), id);
    if (answer === undefined) {
      throw new Error("mcp_service", `the server did not answer ${method}`);
    }
    if (answer.error !== undefined) {
      throw new Error("mcp_service", answer.error);
    }
    return answer.result;
  }

  /** One notification: accepted, or the `mcp_service` error. */
  async notify(method: string, params?: unknown): Promise<void> {
    const response = await this.#post(params === undefined ? { jsonrpc: "2.0", method } : { jsonrpc: "2.0", method, params });
    await response.body?.cancel().catch(() => undefined);
  }

  /** Rule 5: end the session. Nothing is asked on it after. */
  async close(): Promise<void> {
    if (this.#session === undefined) {
      return;
    }
    const headers = this.#headers();
    this.#session = undefined;
    try {
      const response = await fetch(this.#url, { method: "DELETE", headers });
      await response.body?.cancel().catch(() => undefined);
    } catch {
      // A session the server has already let go of is closed all the same.
    }
  }

  /** Rule 1. */
  #headers(): Record<string, string> {
    const headers: Record<string, string> = {
      "content-type": "application/json",
      accept: "application/json, text/event-stream",
    };
    if (this.#session !== undefined) {
      headers["mcp-session-id"] = this.#session;
    }
    if (this.#protocol !== undefined) {
      headers["mcp-protocol-version"] = this.#protocol;
    }
    return headers;
  }

  async #post(message: unknown): Promise<Response> {
    let response: Response;
    try {
      response = await fetch(this.#url, { method: "POST", headers: this.#headers(), body: JSON.stringify(message) });
    } catch (cause) {
      throw new Error("mcp_service", cause);
    }
    if (!response.ok) {
      await response.body?.cancel().catch(() => undefined);
      throw new Error("mcp_service", `the server answered ${response.status}`);
    }
    this.#session ??= response.headers.get("mcp-session-id") ?? undefined;
    return response;
  }

  async #json(response: Response): Promise<unknown> {
    try {
      return await response.json();
    } catch (cause) {
      throw new Error("mcp_service", cause);
    }
  }

  /** The response with `id` in a body of one message or a batch. */
  #find(body: unknown, id: number): Message | undefined {
    const messages: unknown[] = Array.isArray(body) ? body : [body];
    for (const message of messages) {
      const answer = this.#route(message, id);
      if (answer !== undefined) {
        return answer;
      }
    }
    return undefined;
  }

  /** Rules 2 and 3 for one message: the answer to `id`, or `undefined` after serving or ignoring it. */
  #route(message: unknown, id: number): Message | undefined {
    if (typeof message !== "object" || message === null) {
      return undefined;
    }
    const read = message as Message;
    if (typeof read.method === "string") {
      if (read.id !== undefined) {
        void this.#post({ jsonrpc: "2.0", id: read.id, error: { code: -32601, message: `method not found: ${read.method}` } }).then(
          (response) => response.body?.cancel(),
          () => undefined,
        );
      }
      return undefined;
    }
    return read.id === id ? read : undefined;
  }

  /** Rule 2 for an event stream: its events read until the answer to `id`. */
  async #stream(response: Response, id: number): Promise<Message | undefined> {
    const body = response.body;
    if (body === null) {
      return undefined;
    }
    for await (const data of events(body)) {
      let message: unknown;
      try {
        message = JSON.parse(data);
      } catch {
        continue;
      }
      const answer = this.#find(message, id);
      if (answer !== undefined) {
        return answer;
      }
    }
    return undefined;
  }
}

/**
 * The `data` of every event of a `text/event-stream` body, each event's
 * lines joined by newlines, as the event stream format states: lines
 * end with CR, LF or CRLF; a blank line dispatches; a line beginning
 * `:` is a comment; one space after a field's colon is not part of the
 * value. Leaving the loop early cancels the body.
 */
async function* events(body: ReadableStream<Uint8Array>): AsyncGenerator<string> {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  let data: string[] = [];
  try {
    for (;;) {
      const { value, done } = await reader.read();
      buffer += done ? decoder.decode() : decoder.decode(value, { stream: true });
      for (;;) {
        const end = buffer.search(/\r\n|\r|\n/);
        // A CR at the very end may be half of a CRLF: wait for the rest.
        if (end < 0 || (!done && end === buffer.length - 1 && buffer[end] === "\r")) {
          break;
        }
        const line = buffer.slice(0, end);
        buffer = buffer.slice(end + (buffer.startsWith("\r\n", end) ? 2 : 1));
        if (line === "") {
          if (data.length > 0) {
            yield data.join("\n");
            data = [];
          }
          continue;
        }
        if (line.startsWith(":")) {
          continue;
        }
        const colon = line.indexOf(":");
        const field = colon < 0 ? line : line.slice(0, colon);
        const value_ = colon < 0 ? "" : line.slice(colon + 1);
        if (field === "data") {
          data.push(value_.startsWith(" ") ? value_.slice(1) : value_);
        }
      }
      if (done) {
        if (data.length > 0) {
          yield data.join("\n");
        }
        return;
      }
    }
  } finally {
    await reader.cancel().catch(() => undefined);
  }
}
