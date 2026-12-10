// Opening a connection: which one, and to which scope.

import { z } from "zod";
import { Scope } from "../../../../container_proxy/inside/postgres.js";

/**
 * The opening half of a connection: the id it is called by, and the
 * scope it reaches.
 *
 * The party that opens the first half carries this — the proxy to its
 * server, the provider to its caller — with an id it minted and the
 * scope the container's driver chose by the port it dialed; the other
 * half quotes the id alone, as a `Postgres`: the scope is said once,
 * by whoever opens the connection. The scope rides the opening half
 * because nothing past the proxy reads a byte of the connection
 * either: the driver names a database in its startup message too, but
 * that is pgwire, which nothing on the way reads, and the port was the
 * only place the container said which scope it meant. The caller takes
 * the scope from here, never from the bytes.
 *
 * Five bytes: the id, four big-endian, then the scope, one byte —
 * `0` `instance`, `1` `template`, `2` `image`.
 */
export const Connect = z.object({
  /** What this connection is called, chosen by the party that opened it. */
  connection_id: z.number().int().min(0).max(0xffffffff),
  /** Which of the container's scopes the connection reaches. */
  scope: Scope,
});
export type Connect = z.infer<typeof Connect>;

/** The bytes a connect occupies: the id's four, the scope's one. */
export const CONNECT_LEN = 5;

/** The scope's byte, in the order `Scope` states them. */
const SCOPE_BYTES: readonly Scope[] = ["instance", "template", "image"];

/**
 * A Postgres connect request that could not be read: `length`, a
 * payload that was not five bytes, carrying however many there were;
 * or `scope`, a scope byte that is none of the three, carrying the
 * byte.
 */
export class ConnectError extends Error {
  /** Which of the two ways it failed. */
  readonly kind: "length" | "scope";
  /** How many bytes there were (`length`), or the scope byte (`scope`). */
  readonly value: number;

  constructor(kind: "length" | "scope", value: number) {
    super(
      kind === "length"
        ? `postgres connect request is ${value} bytes, not ${CONNECT_LEN}`
        : `postgres connect request names scope ${value}, which is none of 0, 1 and 2`,
    );
    this.name = "ConnectError";
    this.kind = kind;
    this.value = value;
  }
}

/**
 * The id's four big-endian bytes, then the scope's one. Named for the
 * type, because its module is flattened beside `Postgres`'s.
 */
export function encodeConnect(connect: Connect): Uint8Array {
  const out = new Uint8Array(CONNECT_LEN);
  new DataView(out.buffer).setUint32(0, connect.connection_id, false);
  out[4] = SCOPE_BYTES.indexOf(connect.scope);
  return out;
}

/** The ask out of exactly five bytes; any other length, or a scope byte that is none of the three, is a `ConnectError`. */
export function decodeConnect(bytes: Uint8Array): Connect {
  if (bytes.length !== CONNECT_LEN) {
    throw new ConnectError("length", bytes.length);
  }
  const scope = SCOPE_BYTES[bytes[4]!];
  if (scope === undefined) {
    throw new ConnectError("scope", bytes[4]!);
  }
  return {
    connection_id: new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, false),
    scope,
  };
}
