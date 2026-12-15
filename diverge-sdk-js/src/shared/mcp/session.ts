// Which MCP session an exchange toward a tool container belongs to.
//
// A tool container's proxy holds one MCP session to the container's
// server per caller, each opened by an `initialize` whose `_meta`
// carries the caller under `KEY`. So every exchange the caller's side
// sends toward a tool container names its session: the `Caller`, as
// the daemon attests it. The rules:
//
// 1. A `Sessioned` request is one JSON object:
//    `{"session": <the caller>, "params": <the request's own JSON>}`,
//    `params` absent when the request has no bytes of its own — the
//    notifications request and the close.
// 2. Two callers are one session when their `key`s are one: an agent
//    by its template and its index, a client by its issuer, its
//    subject and its scope, a tool by its template, its owner and its
//    scope — one connect scope, one session. The image and the name are not
//    the session's, so an agent renamed keeps its session.
// 3. Only the exchanges toward a tool container carry a session.
// 4. A session ends when its caller's side closes it (`close_session`).

import { DecodeError, jsonOf, text } from "../../wire/decode.js";
import { json, utf8 } from "../../wire/encode.js";
import * as daemons_id from "../../daemon/endpoints/daemons/id.js";
import { Caller } from "./attestation/caller.js";
import * as call_tool from "./call_tool/request/request.js";
import * as close_session from "./close_session/request/request.js";
import * as list_resources from "./list_resources/request/request.js";
import * as list_tools from "./list_tools/request/request.js";
import * as notifications from "./notifications/request/request.js";
import * as read_resource from "./read_resource/request/request.js";

/** A request with the session it belongs to. */
export interface Sessioned<R> {
  /** The caller whose session the request goes to. */
  session: Caller;
  /** The request. */
  request: R;
}

/**
 * Rule 2: the session's identity. A daemon is written as the Rust
 * writes it here, the record's 64-bit number in decimal and not its
 * base62 ID, so that a key made here is the daemon's own.
 */
export function key(caller: Caller): string {
  switch (caller.kind) {
    case "agent":
      return `agent:${caller.template}:${caller.index}`;
    case "client":
      return `client:${caller.identity.issuer}:${caller.identity.subject}:${caller.scope}`;
    case "public":
      return `public:${caller.scope}`;
    case "tool": {
      const { tool, scope } = caller;
      const { template, owner } = tool;
      if (owner === "template") {
        return `tool:${template}:template:${scope}`;
      }
      if ("agent" in owner) {
        return `tool:${template}:agent:${owner.agent.template}:${owner.agent.index}:${scope}`;
      }
      // Another daemon's tool calls no tool here, and is never a
      // caller; its key is its own all the same.
      const route = (owner.daemon.route ?? []).map((hop) => daemons_id.value(hop).toString()).join(".");
      return `tool:${template}:daemon:${daemons_id.value(owner.daemon.daemon).toString()}:${route}:${scope}`;
    }
  }
}

/** A request a session can carry: its own bytes, and back from them. */
export interface Carried<R> {
  /** The request's own bytes; empty for a request that has none. */
  params(request: R): Uint8Array;
  /** The request read back from its own bytes. */
  fromParams(bytes: Uint8Array): R;
}

/** `tools/list`, whose bytes are its params as JSON. */
export const listTools: Carried<list_tools.Request> = { params: list_tools.encode, fromParams: list_tools.decode };
/** `resources/list`, whose bytes are its params as JSON. */
export const listResources: Carried<list_resources.Request> = { params: list_resources.encode, fromParams: list_resources.decode };
/** `tools/call`, whose bytes are its params as JSON. */
export const callTool: Carried<call_tool.Request> = { params: call_tool.encode, fromParams: call_tool.decode };
/** `resources/read`, whose bytes are its params as JSON. */
export const readResource: Carried<read_resource.Request> = { params: read_resource.encode, fromParams: read_resource.decode };
/** The notifications request, which has no bytes. */
export const notificationsRequest: Carried<notifications.Request> = { params: () => new Uint8Array(0), fromParams: () => null };
/** The close, which has no bytes either: the session is the whole of it. */
export const closeSession: Carried<close_session.Request> = { params: () => new Uint8Array(0), fromParams: () => null };

/** Rule 1, written: the session, then the request's own bytes as `params` where it has any. */
export function encode<R>(sessioned: Sessioned<R>, carried: Carried<R>): Uint8Array {
  const params = carried.params(sessioned.request);
  const session = text(json(Caller, sessioned.session));
  return utf8(params.length === 0 ? `{"session":${session}}` : `{"session":${session},"params":${text(params)}}`);
}

/**
 * Rule 1, read: the object, then the request from its `params` —
 * `null` when absent, which the notifications request ignores and a
 * list reads as no params.
 */
export function decode<R>(bytes: Uint8Array, carried: Carried<R>): Sessioned<R> {
  const envelope = jsonOf(bytes);
  if (typeof envelope !== "object" || envelope === null || Array.isArray(envelope)) {
    throw new DecodeError("body");
  }
  const members = envelope as { session?: unknown; params?: unknown };
  const session = Caller.safeParse(members.session);
  if (!session.success) {
    throw new DecodeError("body", undefined, session.error);
  }
  let request: R;
  try {
    request = carried.fromParams(utf8(JSON.stringify(members.params ?? null)));
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
  return { session: session.data, request };
}
