// What a server's channel request frame carries for a tool container
// begin.

import { DecodeError, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as connect from "../../../../../../../shared/containers/postgres/request/connect.js";

/**
 * What the proxy asks the server for once a tool container has begun.
 * A payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `postgres`: the proxy's half of a database connection the container's driver opened, by an id the proxy minted and the scope whose listener the driver dialled; what comes back is everything the database says, and the server opens the other half, or declines by finishing this one with nothing before it |
 * | `1` | `civilization`: a civilization connection the program opened, by the id the proxy minted — the proxy's half, on which comes everything the CIVILIZATION says; its finish is the connection closed, an empty finish the connection declined |
 *
 * Two: everything a tool container asks of the world outside — its
 * database connections, its civilization connection — which the server
 * relays to the caller as the provider protocol's own channel requests.
 * No tool call outward: a tool container makes none, and a proxy
 * serving one answers its program's MCP client with an error; an agent
 * container's begin has those asks beside these two.
 */
export type Frame = { readonly postgres: connect.Connect } | { readonly civilization: civilization.Civilization };

const POSTGRES = 0;
const CIVILIZATION = 1;

/** The tag, then the ask's own bytes: a connect's five, a civilization connection's id four. */
export function encode(frame: Frame): Uint8Array {
  return "postgres" in frame ? tagged(POSTGRES, connect.encodeConnect(frame.postgres)) : tagged(CIVILIZATION, civilization.encode(frame.civilization));
}

/** An ask out of its payload; a tag that names none is `unexpected_tag`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case POSTGRES:
      return { postgres: connect.decodeConnect(rest) };
    case CIVILIZATION:
      return { civilization: civilization.decode(rest) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
