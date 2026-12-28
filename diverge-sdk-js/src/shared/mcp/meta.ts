// The key under which an attestation rides a `_meta`.

import type { Attested } from "./attestation/attested.js";
import { written } from "../../wire/encode.js";
import { Caller } from "./attestation/caller.js";

/**
 * The one key this SDK claims in MCP's `_meta`: the attestation of
 * who is asking, on a request, or who answered, on a response. A
 * dotted name, as MCP reserves `_meta` keys to their owners.
 */
export const KEY = "diverge.network";

/** A `_meta` object: MCP's general field, any members. */
export type Meta = Record<string, unknown>;

/** Put an attestation on a `_meta`, replacing one there. */
export function attest(meta: Meta, attestation: Attested): void {
  meta[KEY] = attestation;
}

/**
 * `attest` on a request's params, whose `_meta` is made when the
 * request carried none.
 */
export function attest_request(params: { _meta?: Meta | undefined }, attestation: Attested): void {
  const meta: Meta = params._meta ?? {};
  params._meta = meta;
  attest(meta, attestation);
}

/**
 * The value of the `diverge.network` header the civilization sets on a
 * frontend request and on an API request: the caller as JSON, every
 * character outside ASCII written as a `\uXXXX` escape (a surrogate
 * pair beyond the basic plane, each half its own), so the value is a
 * valid HTTP header value and parses to the same `Caller` as the
 * `_meta` value does; written as its schema states it, the Rust's
 * member order.
 */
export function header(caller: Caller): string {
  return JSON.stringify(written(Caller, caller)).replace(/[^\x00-\x7f]/g, (unit) => `\\u${unit.charCodeAt(0).toString(16).padStart(4, "0")}`);
}
