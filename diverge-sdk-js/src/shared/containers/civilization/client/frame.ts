// One client frame of the civilization connection, as it crosses a wire.

import { CHANNEL_REQUEST, CHANNEL_RESPONSE, CHANNEL_RESPONSE_FINISH, CREDIT, REQUEST } from "../../../../wire/frame/kind.js";
import { joinHeader, splitHeader } from "../../../../wire/frame/header.js";
import { FrameError } from "../../../../wire/frame/error.js";

/**
 * One client frame of the civilization protocol, as the program sent it on
 * the proxy's `/civilization`: a request opening a scope, a channel request
 * on one, a channel response or its finish answering a channel the
 * civilization opened on one, or a credit, passed as it is. Every variant is
 * the wire's own client frame of the same name, with the same members;
 * the one the wire has and this does not is `auth`, which never passes.
 *
 * On the wire: the client frame's own bytes — its type byte, the
 * scope, the channel, the payload — exactly as the wire lays them out,
 * with no tag in front, so that a bridge forwards bytes. An auth
 * frame, type `0`, does not decode.
 */
export type Frame =
  | { readonly kind: "request"; readonly scope: number; readonly payload: Uint8Array }
  | { readonly kind: "channel_request"; readonly scope: number; readonly channel: number; readonly payload: Uint8Array }
  | { readonly kind: "channel_response"; readonly scope: number; readonly channel: number; readonly payload: Uint8Array }
  | { readonly kind: "channel_response_finish"; readonly scope: number; readonly channel: number }
  | { readonly kind: "credit"; readonly scope: number; readonly channel: number; readonly credit: number };

/**
 * A `Frame` that owns its payload: the same frames, for a relay that
 * keeps one past the message it arrived in. In this package every
 * payload is its own `Uint8Array`, so the two are one type.
 */
export type Owned = Frame;

/** An auth frame where a civilization connection's frame was expected: it does not pass. */
export class Auth extends Error {
  constructor() {
    super("an auth frame does not pass on a civilization connection");
    this.name = "Auth";
  }
}

/** The scope the frame is on. */
export function scope(frame: Frame): number {
  return frame.scope;
}

/** The client frame's own encoding, and nothing in front of it. */
export function encode(frame: Frame): Uint8Array {
  switch (frame.kind) {
    case "request":
      return joinHeader(REQUEST, frame.scope, 0, frame.payload);
    case "channel_request":
      return joinHeader(CHANNEL_REQUEST, frame.scope, frame.channel, frame.payload);
    case "channel_response":
      return joinHeader(CHANNEL_RESPONSE, frame.scope, frame.channel, frame.payload);
    case "channel_response_finish":
      return joinHeader(CHANNEL_RESPONSE_FINISH, frame.scope, frame.channel);
    case "credit":
      return joinHeader(CREDIT, frame.scope, frame.channel, Uint8Array.of(frame.credit));
  }
}

/**
 * A client frame out of its bytes: a `FrameError` for bytes that are no
 * client frame — shorter than the header, or of a type a client does
 * not send — and `Auth` for an auth frame.
 */
export function decode(bytes: Uint8Array): Frame {
  const { type, scope, channel, payload } = splitHeader(bytes);
  switch (type) {
    case 0:
      throw new Auth();
    case REQUEST:
      return { kind: "request", scope, payload };
    case CHANNEL_REQUEST:
      return { kind: "channel_request", scope, channel, payload };
    case CHANNEL_RESPONSE:
      return { kind: "channel_response", scope, channel, payload };
    case CHANNEL_RESPONSE_FINISH:
      return { kind: "channel_response_finish", scope, channel };
    case CREDIT: {
      const credit = payload[0];
      if (credit === undefined) {
        throw new FrameError("truncated");
      }
      return { kind: "credit", scope, channel, credit };
    }
    default:
      throw new FrameError("unknown_type", type);
  }
}
