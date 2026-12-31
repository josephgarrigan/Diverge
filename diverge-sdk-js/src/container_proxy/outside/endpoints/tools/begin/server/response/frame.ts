// What a server's response frame carries for a tool container begin.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Error } from "../../../../../../../shared/error.js";
import { Registered } from "./registered.js";

/**
 * A begin's answer: that the connection has begun, then the proxy's
 * word whenever the container goes active and inactive, for as long as
 * the connection lives — or a failure. A payload leads with one byte
 * saying which — `0` `begun`, `1` `error`, `2` `active`, `3`
 * `inactive` — and the rest is that variant's own JSON, or nothing:
 * the two bare words carry nothing after the byte.
 *
 * | the scope | means |
 * |-----------|-------|
 * | a begun, then quiet, and stays open | the connection has begun, its server has named itself, and no exchange has been in flight |
 * | a begun, an active, and stays open | one or more MCP exchanges are in flight: the container is serving |
 * | …an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
 * | an error, then a finish | it has not begun — this connection had already begun, the arguments were refused, or its server gave itself no name |
 * | a finish, with no error | the proxy is ending |
 *
 * The proxy marks the activity, and only the proxy can. An exchange is
 * one of the four MCP calls the server opens into the container —
 * `tools/list`, `resources/list`, `tools/call`, `resources/read`;
 * notifications are no exchange. The proxy counts them in flight: the
 * count going from none to one is `active`, sent before that exchange
 * is delivered, and from one to none `inactive`, sent after the last
 * is answered. Nothing the program says is read as either word.
 *
 * - `begun`: the connection has begun, the container holds its
 *   arguments for its life, and this is the name its server gives
 *   itself, a `Registered`.
 *   Arrives once, when the container's server has taken the
 *   arguments, answered its registration and named itself; a channel
 *   on this scope is opened only after it.
 * - `error`: a second begin on a connection that had one, arguments
 *   the container refused, in the container's server's own words —
 *   or a server that gives itself no name, or one with nothing left
 *   of it once folded: see `Registered`. The one variant that ends
 *   the scope rather than adding to it.
 * - `active`: an exchange is in flight where none was. Never twice
 *   without an `inactive` between.
 * - `inactive`: the last exchange in flight has been answered. Never
 *   without an `active` before it.
 */
export const Frame = z.union([
  /** Tag `0`. */
  z.strictObject({ begun: Registered }),
  /** Tag `1`. */
  z.strictObject({ error: Error }),
  /** Tag `2`, and nothing after it. */
  z.literal("active"),
  /** Tag `3`, and nothing after it. */
  z.literal("inactive"),
  /**
   * The registration or the error there was to answer with is over
   * `MAX_VALUE_SIZE`, and it has not begun: the finish follows. Tag `4`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

const BEGUN = 0;
const ERROR = 1;
/** Tag for `active`. Public, so the proxy writes the one byte that is the whole frame. */
export const ACTIVE = 2;
/** Tag for `inactive`. Public, so the proxy writes the one byte that is the whole frame. */
export const INACTIVE = 3;
/** Tag for `too_large`. */
export const TOO_LARGE = 4;

/** A tag, and that variant's own JSON — or the tag alone. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  if (frame === "active") {
    return tagged(ACTIVE);
  }
  if (frame === "inactive") {
    return tagged(INACTIVE);
  }
  return "begun" in frame ? tagged(BEGUN, json(Registered, frame.begun)) : tagged(ERROR, json(Error, frame.error));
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
      return { begun: body(() => Registered.parse(valueOf(rest))) };
    case ERROR:
      return { error: body(() => Error.parse(valueOf(rest))) };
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
