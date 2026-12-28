// Cancels: how a request, or one channel inside it, is stopped.
//
// The rules, the same for every protocol spoken over this wire:
//
// 1. A cancel is a channel request, a frame of the thing it stops. A
//    request that can be stopped defines its own; a channel that can
//    be stopped apart from its scope has one of its own on that scope,
//    carrying the number of the channel it stops. A channel with none
//    is stopped only with its scope.
// 2. A cancel needs no room and never waits, as a finish does not
//    (`client/window.ts`).
// 3. A cancel takes effect where it arrives: from that moment nothing
//    more is sent on what was cancelled but its finish.
// 4. A cancel is answered by its own channel's finish alone, which
//    nobody need read.
// 5. A cancel of something already ended is nothing.
// 6. A reader let go of before its stream's finish sends the cancel of
//    what it read, where there is one (`client/receiver.ts`).
// 7. One way. A client cancels what it asked for. No server sends its
//    client a cancel of the wire's: where a server has no use for more
//    of what its client streams to it, it goes on taking it, and the
//    client stops at the outcome it is given. An endpoint whose server
//    needs to stop an answer its client streams defines a request of
//    its own for it, which is an ordinary channel request: it needs
//    room, it is read by whoever serves the scope's asks, and none of
//    these rules is about it.
//
// What a request says of cancels is a `Cancels`, and a protocol's
// table of them, by the request's payload, is a `Protocol`: the
// civilization's is `civilization.endpoints.cancels`.

/** A request's own cancel: none; the channel request with one tag; or any channel request at all. */
export type ScopeCancel = { readonly kind: "none" } | { readonly kind: "tag"; readonly tag: number } | { readonly kind: "any" };

/** What one request says of cancels. */
export interface Cancels {
  /** The cancel of the request itself. */
  readonly scope: ScopeCancel;
  /** The channels with a cancel of their own: the tag that opens one, and the tag that cancels it. */
  readonly channels: ReadonlyArray<readonly [opens: number, cancels: number]>;
}

/** Nothing in the request is cancelled. */
export const NONE: Cancels = { scope: { kind: "none" }, channels: [] };

/** A request cancelled by the channel request with `tag`. */
export function scope(tag: number): Cancels {
  return { scope: { kind: "tag", tag }, channels: [] };
}

/** A request cancelled by any channel request in it. */
export function any(): Cancels {
  return { scope: { kind: "any" }, channels: [] };
}

/** `cancels`, and these channels each with a cancel of its own. */
export function withChannels(cancels: Cancels, channels: ReadonlyArray<readonly [opens: number, cancels: number]>): Cancels {
  return { scope: cancels.scope, channels };
}

/** What a cancel stops: its scope, or the one channel it names. */
export type Cancelled = { readonly kind: "scope" } | { readonly kind: "channel"; readonly channel: number };

/**
 * What the channel request with `payload` cancels, if it is a cancel.
 *
 * 1. The scope's cancel is known by its tag, the payload's first byte;
 *    where any channel request is, by being one.
 * 2. A channel's cancel is known by its tag, and names its channel in
 *    the four bytes after it, big-endian. One too short to is no
 *    cancel.
 * 3. Anything else is not a cancel.
 */
export function recognize(cancels: Cancels, payload: Uint8Array): Cancelled | undefined {
  if (cancels.scope.kind === "any") {
    return { kind: "scope" };
  }
  const tag = payload[0];
  if (tag === undefined) {
    return undefined;
  }
  if (cancels.scope.kind === "tag" && cancels.scope.tag === tag) {
    return { kind: "scope" };
  }
  if (cancels.channels.some(([, cancel]) => cancel === tag)) {
    const channel = channelOf(payload);
    return channel === undefined ? undefined : { kind: "channel", channel };
  }
  return undefined;
}

/** The number a channel cancel carries after its tag; `undefined` for a payload too short to hold one. */
export function channelOf(payload: Uint8Array): number | undefined {
  if (payload.length < 5) {
    return undefined;
  }
  return new DataView(payload.buffer, payload.byteOffset, payload.byteLength).getUint32(1, false);
}

/** The payload that cancels the request: its one tag, or nothing where any channel request does. `undefined` with none. */
export function ofScope(cancels: Cancels): Uint8Array | undefined {
  switch (cancels.scope.kind) {
    case "none":
      return undefined;
    case "tag":
      return Uint8Array.of(cancels.scope.tag);
    case "any":
      return new Uint8Array(0);
  }
}

/** The payload that cancels `channel`, which the channel request `opening` opened. `undefined` where that channel has no cancel. */
export function ofChannel(cancels: Cancels, opening: Uint8Array, channel: number): Uint8Array | undefined {
  const tag = opening[0];
  const found = cancels.channels.find(([opens]) => opens === tag);
  return found === undefined ? undefined : channelCancel(found[1], channel);
}

/** A channel's cancel: its tag, and the channel's number, `u32` big-endian. */
export function channelCancel(tag: number, channel: number): Uint8Array {
  const bytes = new Uint8Array(5);
  bytes[0] = tag;
  new DataView(bytes.buffer).setUint32(1, channel, false);
  return bytes;
}

/** What each request of one protocol says of cancels, by its payload. */
export type Protocol = (payload: Uint8Array) => Cancels;

/** The protocol in which nothing is cancelled. */
export const none: Protocol = () => NONE;
