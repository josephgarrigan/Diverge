// Every request the server can open a scope with.

import { NONE, type Cancels } from "../../../wire/cancel.js";
import * as agents from "./agents/begin/client/request/frame.js";
import * as api from "./api/client/request/frame.js";
import * as api_channel from "./api/client/channel_request/frame.js";
import * as exec from "./exec/client/request/frame.js";
import * as exec_channel from "./exec/client/channel_request/frame.js";
import * as frontend from "./frontend/client/request/frame.js";
import * as frontend_channel from "./frontend/client/channel_request/frame.js";
import * as read from "./filesystem/read/client/request/frame.js";
import * as read_channel from "./filesystem/read/client/channel_request/frame.js";
import * as terminal from "./terminal/client/request/frame.js";
import * as terminal_channel from "./terminal/client/channel_request/frame.js";
import * as tools from "./tools/begin/client/request/frame.js";
import * as tools_channel from "./tools/begin/client/channel_request/frame.js";
import * as tree from "./filesystem/tree/client/request/frame.js";
import * as tree_channel from "./filesystem/tree/client/channel_request/frame.js";
import * as write from "./filesystem/write/client/request/frame.js";
import * as write_channel from "./filesystem/write/client/channel_request/frame.js";

/**
 * The payload of a request frame: one variant per scope, in tag order,
 * plus `invalid`. This is the only place the tag values meet: each
 * request states its own in its own module, and nothing else can see
 * all of them at once — so this is what the table in
 * `outside.endpoints` is a table OF.
 *
 * | tag | variant |
 * |-----|---------|
 * | `0` | `agents_begin`: begin the server's work on an agent container |
 * | `1` | `tools_begin`: begin the server's work on a tool container |
 * | `2` | unused |
 * | `3` | `filesystem_tree`: watch the container's tree |
 * | `4` | `filesystem_read`: read one file out of the container |
 * | `5` | `filesystem_write`: write one file into the container |
 * | `6` | unused |
 * | `7` | `exec`: run one command in the container, its output streamed |
 * | `8` | `terminal`: an interactive shell in the container, on a terminal |
 * | `9` | `frontend`: one HTTP request to the program's frontend |
 * | `10` | `api`: one HTTP request to the program's API |
 *
 * `invalid` is something this version cannot read, kept as it arrived.
 * It has no tag of its own: it is what a request BECOMES when the
 * proxy cannot make one of the others out of it, so it carries the
 * payload verbatim and encodes back to exactly those bytes. It is
 * answered, not dropped: the proxy finishes the scope over it with
 * nothing in front — nine scopes have nine error vocabularies, and
 * an invalid request names none of them, where a finish with nothing
 * before it is already what the wire means by a request that could not
 * be served. It carries no reason, because the proxy has the bytes and
 * can ask the specific request to decode them, which answers
 * precisely.
 */
export type ClientRequest =
  | { readonly agents_begin: agents.Frame }
  | { readonly tools_begin: tools.Frame }
  | { readonly filesystem_tree: tree.Frame }
  | { readonly filesystem_read: read.Frame }
  | { readonly filesystem_write: write.Frame }
  | { readonly exec: exec.Frame }
  | { readonly terminal: terminal.Frame }
  | { readonly frontend: frontend.Frame }
  | { readonly api: api.Frame }
  | { readonly invalid: Uint8Array };

/** The request's payload: every request is its tag and then JSON; an `invalid` one is its bytes as they arrived. */
export function encodeClientRequest(request: ClientRequest): Uint8Array {
  if ("agents_begin" in request) {
    return agents.encode(request.agents_begin);
  }
  if ("tools_begin" in request) {
    return tools.encode(request.tools_begin);
  }
  if ("filesystem_tree" in request) {
    return tree.encode(request.filesystem_tree);
  }
  if ("filesystem_read" in request) {
    return read.encode(request.filesystem_read);
  }
  if ("filesystem_write" in request) {
    return write.encode(request.filesystem_write);
  }
  if ("exec" in request) {
    return exec.encode(request.exec);
  }
  if ("terminal" in request) {
    return terminal.encode(request.terminal);
  }
  if ("frontend" in request) {
    return frontend.encode(request.frontend);
  }
  if ("api" in request) {
    return api.encode(request.api);
  }
  return request.invalid;
}

/**
 * Dispatch on the tag, and fall back to `invalid` rather than refusing:
 * decoding cannot fail. A payload this does not understand — an
 * unknown tag, a body that will not parse, no bytes at all — becomes
 * `invalid`, so the proxy always has a request to answer and a
 * malformed one is a scope like any other. Each request is handed the
 * WHOLE payload, tag included, because each checks its own tag.
 */
export function decodeClientRequest(bytes: Uint8Array): ClientRequest {
  const read_ = <T>(decode: (bytes: Uint8Array) => T, wrap: (frame: T) => ClientRequest): ClientRequest => {
    try {
      return wrap(decode(bytes));
    } catch {
      return { invalid: bytes };
    }
  };
  switch (bytes[0]) {
    case 0:
      return read_(agents.decode, (frame) => ({ agents_begin: frame }));
    case 1:
      return read_(tools.decode, (frame) => ({ tools_begin: frame }));
    case 3:
      return read_(tree.decode, (frame) => ({ filesystem_tree: frame }));
    case 4:
      return read_(read.decode, (frame) => ({ filesystem_read: frame }));
    case 5:
      return read_(write.decode, (frame) => ({ filesystem_write: frame }));
    case 7:
      return read_(exec.decode, (frame) => ({ exec: frame }));
    case 8:
      return read_(terminal.decode, (frame) => ({ terminal: frame }));
    case 9:
      return read_(frontend.decode, (frame) => ({ frontend: frame }));
    case 10:
      return read_(api.decode, (frame) => ({ api: frame }));
    default:
      return { invalid: bytes };
  }
}

/**
 * What each request says of cancels, by its payload: the table a
 * connection carrying a container proxy's requests is opened with, at
 * either end. See `wire/cancel.ts`. The rules:
 *
 * 1. A request is known by the tag its payload leads with, the one
 *    `ClientRequest` is decoded by; nothing else of it is read.
 * 2. A request that has a `client.channel_request` says so itself, in
 *    the `CANCELS` beside its frame, and this names it.
 * 3. Every other request — one that answers once, an unknown tag, an
 *    empty payload — has nothing that is cancelled.
 */
export function cancels(payload: Uint8Array): Cancels {
  switch (payload[0]) {
    case 1:
      return tools_channel.CANCELS;
    case 3:
      return tree_channel.CANCELS;
    case 4:
      return read_channel.CANCELS;
    case 5:
      return write_channel.CANCELS;
    case 7:
      return exec_channel.CANCELS;
    case 8:
      return terminal_channel.CANCELS;
    case 9:
      return frontend_channel.CANCELS;
    case 10:
      return api_channel.CANCELS;
    default:
      return NONE;
  }
}
