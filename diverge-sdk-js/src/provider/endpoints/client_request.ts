// Every request a client can open a scope with: the provider
// protocol's table of tags as a type, the one place the values meet,
// and what each request says of cancels.

import type { Cancels } from "../../wire/cancel.js";
import { NONE } from "../../wire/cancel.js";

import * as containers_agents_run from "./containers/agents/run/client/request/index.js";
import * as containers_tools_run from "./containers/tools/run/client/request/index.js";
import * as images_list from "./images/list/client/request/index.js";
import * as images_push from "./images/push/client/request/index.js";
import * as images_merge from "./images/merge/client/request/index.js";
import * as images_publish from "./images/publish/client/request/index.js";
import * as images_delete from "./images/delete/client/request/index.js";
import * as images_read from "./images/read/client/request/index.js";
import * as info from "./info/client/request/index.js";
import * as capacity from "./capacity/client/request/index.js";
import * as generation from "./generation/client/request/index.js";
import * as expose_url from "./expose/url/client/request/index.js";
import * as expose_run from "./expose/run/client/request/index.js";

import { CANCELS as containers_agents_run_cancels } from "./containers/agents/run/client/channel_request/frame.js";
import { CANCELS as containers_tools_run_cancels } from "./containers/tools/run/client/channel_request/frame.js";
import { CANCELS as images_list_cancels } from "./images/list/client/channel_request/frame.js";
import { CANCELS as images_push_cancels } from "./images/push/client/channel_request/frame.js";
import { CANCELS as images_publish_cancels } from "./images/publish/client/channel_request/frame.js";
import { CANCELS as images_read_cancels } from "./images/read/client/channel_request/frame.js";
import { CANCELS as expose_run_cancels } from "./expose/run/client/channel_request/frame.js";

/**
 * The payload of a request frame, decoded: one variant per scope, in
 * tag order, each `{ kind, frame }` with `kind` the variant's name in
 * snake case and `frame` the request's own; plus `invalid`. This is
 * the only place the tag values meet: each request states its own in
 * its own module, and nothing else can see all of them at once — so
 * this is what the table in `provider.endpoints` is a table OF, and
 * what a provider dispatches on.
 *
 * DECODING CANNOT FAIL. A payload `decode` does not understand — an
 * unknown tag, a body that will not parse, no bytes at all — becomes
 * `invalid`, carrying the payload verbatim, rather than a failure, so
 * a server always has a request to answer and a malformed one is a
 * scope like any other. The alternative, refusing to decode, would
 * leave a server holding bytes it could not name and no scope to
 * complain in; the only thing left would be closing the connection,
 * which punishes a client's whole session for one bad frame.
 */
export type ClientRequest =
  /** Tag `0`. Run an agent in a container. */
  | { readonly kind: "containers_agents_run"; readonly frame: containers_agents_run.Frame }
  /** Tag `1`. Run a tool server in a container. */
  | { readonly kind: "containers_tools_run"; readonly frame: containers_tools_run.Frame }
  /** Tag `14`. List the images in the caller's Store. */
  | { readonly kind: "images_list"; readonly frame: images_list.Frame }
  /** Tag `17`. Push one, without building it. */
  | { readonly kind: "images_push"; readonly frame: images_push.Frame }
  /** Tag `18`. Make one of the platforms of several. */
  | { readonly kind: "images_merge"; readonly frame: images_merge.Frame }
  /** Tag `19`. Send one to a registry. */
  | { readonly kind: "images_publish"; readonly frame: images_publish.Frame }
  /** Tag `20`. Destroy one. */
  | { readonly kind: "images_delete"; readonly frame: images_delete.Frame }
  /** Tag `21`. Ask whether one image can be supplied, and pull its manifests, its blobs and its proof. */
  | { readonly kind: "images_read"; readonly frame: images_read.Frame }
  /** Tag `22`. Ask what the provider is, and what it does. */
  | { readonly kind: "info"; readonly frame: info.Frame }
  /** Tag `23`. Ask how much the caller may still use. */
  | { readonly kind: "capacity"; readonly frame: capacity.Frame }
  /** Tag `24`. State which of the caller's connections are its own now. */
  | { readonly kind: "generation"; readonly frame: generation.Frame }
  /** Tag `30`. Ask for the base URL the caller's exposures are beneath. */
  | { readonly kind: "expose_url"; readonly frame: expose_url.Frame }
  /** Tag `31`. Expose one path beneath it. */
  | { readonly kind: "expose_run"; readonly frame: expose_run.Frame }
  /**
   * Something this version cannot read, kept as it arrived. No tag of
   * its own: it is what a request BECOMES when a server cannot make
   * one of the others out of it, so it carries the payload verbatim
   * and encodes back to exactly those bytes. A server finishes the
   * scope over it with nothing in front — what the wire already means
   * by a request that could not be served, and what every executor
   * reads as its own `unanswered`. It carries no reason: a server that
   * wants one has the bytes and can ask the specific request to
   * decode them, which answers precisely.
   */
  | { readonly kind: "invalid"; readonly bytes: Uint8Array };

/** The format a request's body is written in, where it has one. */
type Format = "json" | "postcard" | null;

interface Row {
  readonly tag: number;
  readonly kind: Exclude<ClientRequest["kind"], "invalid">;
  readonly format: Format;
  readonly request: { encode(frame: never): Uint8Array; decode(bytes: Uint8Array): unknown };
}

/**
 * The table, in tag order. `2` through `13`, `15`, `16` and `25`
 * through `29` are unused: see the table in `provider.endpoints`.
 */
const TABLE: readonly Row[] = [
  { tag: 0, kind: "containers_agents_run", format: "json", request: containers_agents_run },
  { tag: 1, kind: "containers_tools_run", format: "json", request: containers_tools_run },
  { tag: 14, kind: "images_list", format: null, request: images_list },
  { tag: 17, kind: "images_push", format: "json", request: images_push },
  { tag: 18, kind: "images_merge", format: "postcard", request: images_merge },
  { tag: 19, kind: "images_publish", format: "postcard", request: images_publish },
  { tag: 20, kind: "images_delete", format: "postcard", request: images_delete },
  { tag: 21, kind: "images_read", format: "json", request: images_read },
  { tag: 22, kind: "info", format: null, request: info },
  { tag: 23, kind: "capacity", format: null, request: capacity },
  { tag: 24, kind: "generation", format: "json", request: generation },
  { tag: 30, kind: "expose_url", format: null, request: expose_url },
  { tag: 31, kind: "expose_run", format: "json", request: expose_run },
];

const BY_TAG = new Map(TABLE.map((row) => [row.tag, row]));
const BY_KIND = new Map(TABLE.map((row) => [row.kind, row]));

/**
 * The request a payload is: its tag picks the variant, and the
 * request's own `decode` reads the whole payload. Never throws:
 * anything else is `invalid`.
 */
export function decode(bytes: Uint8Array): ClientRequest {
  const row = bytes.length === 0 ? undefined : BY_TAG.get(bytes[0] as number);
  if (row === undefined) {
    return { kind: "invalid", bytes };
  }
  try {
    return { kind: row.kind, frame: row.request.decode(bytes) } as ClientRequest;
  } catch {
    return { kind: "invalid", bytes };
  }
}

/**
 * The payload a request is: its tag and its body, written by the
 * request's own `encode`, or, for `invalid`, the bytes it carries. A
 * body that will not be written is the `ClientRequestEncodeError` of
 * its format.
 */
export function encode(request: ClientRequest): Uint8Array {
  if (request.kind === "invalid") {
    return request.bytes;
  }
  const row = BY_KIND.get(request.kind) as Row;
  try {
    return row.request.encode(request.frame as never);
  } catch (cause) {
    throw new ClientRequestEncodeError(row.format ?? "json", cause);
  }
}

/** Which encoding a request failed in. */
export type ClientRequestEncodeErrorKind = "json" | "postcard";

/**
 * A request that could not be written. Named for the encoding rather
 * than for the request, because the requests share two of them
 * and a kind per request would be many names that mean the same
 * failure.
 */
export class ClientRequestEncodeError extends Error {
  /** Which. */
  readonly kind: ClientRequestEncodeErrorKind;

  constructor(kind: ClientRequestEncodeErrorKind, cause: unknown) {
    super(`request did not serialize as ${kind}`, { cause });
    this.name = "ClientRequestEncodeError";
    this.kind = kind;
  }
}

/**
 * What each request says of cancels, by its payload: the table a
 * connection carrying a provider's requests is opened with —
 * `wire.client.dial`'s `protocol` for a provider. The rules:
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
    case 0:
      return containers_agents_run_cancels;
    case 1:
      return containers_tools_run_cancels;
    case 14:
      return images_list_cancels;
    case 17:
      return images_push_cancels;
    case 19:
      return images_publish_cancels;
    case 21:
      return images_read_cancels;
    case 31:
      return expose_run_cancels;
    default:
      return NONE;
  }
}
