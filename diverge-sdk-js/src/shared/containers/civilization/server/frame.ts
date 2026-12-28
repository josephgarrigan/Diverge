// One server frame of the civilization connection, as it crosses a wire.

import { CHANNEL_REQUEST, CHANNEL_RESPONSE, CHANNEL_RESPONSE_FINISH, CREDIT, RESPONSE, RESPONSE_FINISH } from "../../../../wire/frame/kind.js";
import { joinHeader, splitHeader } from "../../../../wire/frame/header.js";
import { FrameError } from "../../../../wire/frame/error.js";

/**
 * One server frame of the civilization protocol, as the civilization sends it to
 * the program: a response on a scope, the scope's finish, a channel
 * request the civilization opens on a scope, a channel response or its
 * finish answering a channel the program opened, or a credit, passed
 * as it is. Every variant is the wire's own server frame of the same
 * name, with the same members; `auth` is left out, as it is of the
 * client frame.
 *
 * On the wire: the server frame's own bytes, with no tag in front, so
 * that a bridge forwards bytes. An auth frame, type `0`, does not
 * decode.
 */
export type Frame =
  | { readonly kind: "response"; readonly scope: number; readonly payload: Uint8Array }
  | { readonly kind: "response_finish"; readonly scope: number }
  | { readonly kind: "channel_request"; readonly scope: number; readonly channel: number; readonly payload: Uint8Array }
  | { readonly kind: "channel_response"; readonly scope: number; readonly channel: number; readonly payload: Uint8Array }
  | { readonly kind: "channel_response_finish"; readonly scope: number; readonly channel: number }
  | { readonly kind: "credit"; readonly scope: number; readonly channel: number; readonly credit: number };

/**
 * A `Frame` that owns its payload: what the caller's civilization hands
 * back, one per frame the civilization's session sends. In this package
 * every payload is its own `Uint8Array`, so the two are one type.
 */
export type Owned = Frame;

/** An auth frame where a civilization connection's frame was expected: it does not pass. */
export class Auth extends Error {
  constructor() {
    super("an auth frame does not pass on a civilization connection");
    this.name = "Auth";
  }
}

/** The server frame's own encoding, and nothing in front of it. */
export function encode(frame: Frame): Uint8Array {
  switch (frame.kind) {
    case "response":
      return joinHeader(RESPONSE, frame.scope, 0, frame.payload);
    case "response_finish":
      return joinHeader(RESPONSE_FINISH, frame.scope, 0);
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
 * A server frame out of its bytes: a `FrameError` for bytes that are
 * no server frame, and `Auth` for an auth frame.
 */
export function decode(bytes: Uint8Array): Frame {
  const { type, scope, channel, payload } = splitHeader(bytes);
  switch (type) {
    case 0:
      throw new Auth();
    case RESPONSE:
      return { kind: "response", scope, payload };
    case RESPONSE_FINISH:
      return { kind: "response_finish", scope };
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
