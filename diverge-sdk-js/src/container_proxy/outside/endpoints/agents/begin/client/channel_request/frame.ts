// What a client's channel request frame carries for an agent container
// begin.

import { DecodeError, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as enqueue from "../../../../../../../shared/containers/enqueue/request/request.js";
import * as postgres from "../../../../../../../shared/containers/postgres/request/postgres.js";

/**
 * What the server asks the proxy for once an agent container has
 * begun. A payload leads with one byte saying which, and the rest is
 * that variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `postgres`: the server's half of a database connection, quoting the connection the proxy announced; what comes back is everything the container's driver wrote |
 * | `1` | unused |
 * | `2` | `enqueue`: a batch of messages for the agent, in order — starting a loop when none runs, joining its queue when one does — answered once with the batch's fate, then the finish |
 * | `3` | unused |
 * | `4` | unused |
 * | `5` | `civilization`: the server's half of a civilization connection the program opened, by the id the proxy announced; what comes back is everything the PROGRAM sends, its finish the program's socket ended |
 *
 * The first two tags are the same in both begin scopes — the second
 * unused in each — so a reader of one is a reader of both. All of
 * them reach INTO the container: the last hop of what a caller opened
 * on the provider. What comes OUT of the agent — its conversation —
 * is no channel: it rides the begin's own main stream.
 */
export type Frame =
  | { readonly postgres: postgres.Postgres }
  | { readonly enqueue: enqueue.Request }
  | { readonly civilization: civilization.Civilization };

const POSTGRES = 0;
const ENQUEUE = 2;
const CIVILIZATION = 5;

/** The tag, then the ask's own bytes. */
export function encode(frame: Frame): Uint8Array {
  if ("postgres" in frame) {
    return tagged(POSTGRES, postgres.encode(frame.postgres));
  }
  if ("enqueue" in frame) {
    return tagged(ENQUEUE, enqueue.encode(frame.enqueue));
  }
  return tagged(CIVILIZATION, civilization.encode(frame.civilization));
}

/** An ask out of its payload; a tag that names none is `unexpected_tag`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case POSTGRES:
      return { postgres: postgres.decode(rest) };
    case ENQUEUE:
      try {
        return { enqueue: enqueue.decode(rest) };
      } catch (cause) {
        throw cause instanceof DecodeError ? cause : new DecodeError("body", undefined, cause);
      }
    case CIVILIZATION:
      return { civilization: civilization.decode(rest) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
