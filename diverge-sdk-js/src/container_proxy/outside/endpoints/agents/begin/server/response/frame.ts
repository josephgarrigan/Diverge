// What a server's response frame carries for an agent container begin.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { AgenticLoopChunk } from "../../../../../../../provider/endpoints/containers/agents/run/server/response/chunk.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A begin's answer: that the connection has begun, then the agent's
 * conversation for as long as the connection lives, each loop of it
 * bracketed by the proxy's own word that it began and that it ended —
 * or a failure. A payload leads with one byte saying which — `0`
 * `begun`, `1` `error`, `2` `chunk`, `3` `active`, `4` `inactive` —
 * and the rest is that variant's own JSON, or nothing: a begun and the
 * two bare words carry nothing after the byte.
 *
 * | the scope | means |
 * |-----------|-------|
 * | a begun, then quiet, and stays open | the container holds its arguments, and no loop has run |
 * | a begun, an active, then chunks, and stays open | a loop is running, and the agent is speaking |
 * | …an active, chunks, an inactive, and stays open | that loop ran and ended; the agent is quiet until the next message |
 * | an error, then a finish | it has not begun — this connection had already begun, or the arguments were refused |
 * | a finish, with no error | the proxy is ending |
 *
 * The conversation is this stream: what the agent says arrives here,
 * chunk by chunk, in the order the agent's server streams them, and
 * the server carries each one on to the caller as the run scope's own
 * chunk. Nothing opens a loop: an `enqueue` with no loop running
 * starts one, and one while a loop runs joins the queue.
 *
 * The proxy marks the loop, and only the proxy can. A loop is one
 * `POST /run` on the agent's server: it begins when that call answers
 * `2xx`, and it ends when the event stream of that answer ends,
 * however it ends. The proxy says them here as `active` before the
 * loop's first chunk and `inactive` after its last. The program's
 * stream is chunks and only chunks, every one of them a `chunk` here,
 * so nothing a program writes is read as either word. Between an
 * `inactive` and the next `active` the agent says nothing; quiet
 * between an `active` and its `inactive` is an agent still working.
 *
 * - `begun`: the connection has begun, and the container holds its
 *   arguments for its life.
 *   Arrives once; a channel on this scope is opened only after it.
 * - `error`: a second begin on a connection that had one, or
 *   arguments the container refused, in the container's server's own
 *   words. The one variant that ends the scope rather than adding to
 *   it.
 * - `chunk`: one chunk of the agent's conversation, as the agent's
 *   server streamed it — the proxy sets nothing under its `_meta`;
 *   never before `begun`, never outside an `active` and its
 *   `inactive`, never after a finish.
 * - `active`: a loop began. Sent by the proxy, never relayed.
 * - `inactive`: a loop ended — cleanly, or by dying; a loop that
 *   failed said so in a fatal notification chunk before this. Sent by
 *   the proxy, never relayed.
 */
export const Frame = z.union([
  /** Tag `0`, and nothing after it. */
  z.literal("begun"),
  /** Tag `1`. */
  z.strictObject({ error: Error }),
  /** Tag `2`. */
  z.strictObject({ chunk: AgenticLoopChunk }),
  /** Tag `3`, and nothing after it. */
  z.literal("active"),
  /** Tag `4`, and nothing after it. */
  z.literal("inactive"),
  /**
   * In the place of the `begun`, the error there was to answer with is
   * over `MAX_VALUE_SIZE`, and it has not begun: the finish follows.
   * After the `begun`, one chunk is, and is not sent: the conversation
   * goes on. Tag `5`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

const BEGUN = 0;
const ERROR = 1;
/** Tag for `chunk`. Public, so a relay that carries a chunk's JSON without reading it can frame it. */
export const CHUNK = 2;
/** Tag for `active`. Public, so the proxy writes the one byte that is the whole frame. */
export const ACTIVE = 3;
/** Tag for `inactive`. Public, so the proxy writes the one byte that is the whole frame. */
export const INACTIVE = 4;
/** Tag for `too_large`. */
export const TOO_LARGE = 5;

/** A tag, and that variant's own JSON — or the tag alone. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  if (frame === "begun") {
    return tagged(BEGUN);
  }
  if (frame === "active") {
    return tagged(ACTIVE);
  }
  if (frame === "inactive") {
    return tagged(INACTIVE);
  }
  if ("error" in frame) {
    return tagged(ERROR, json(Error, frame.error));
  }
  return tagged(CHUNK, json(AgenticLoopChunk, frame.chunk));
}

/** A frame out of its payload. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  const body = <T>(read: () => T): T => {
    try {
      return read();
    } catch (cause) {
      throw cause instanceof DecodeError ? cause : new DecodeError("body", undefined, cause);
    }
  };
  switch (tag) {
    case BEGUN:
      return "begun";
    case ERROR:
      return { error: body(() => Error.parse(valueOf(rest))) };
    case CHUNK:
      return { chunk: body(() => AgenticLoopChunk.parse(valueOf(rest))) };
    case ACTIVE:
      return "active";
    case INACTIVE:
      return "inactive";
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
