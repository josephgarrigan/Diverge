"""Cancels: how what is running in a scope is stopped.

A cancel is no frame type of its own. It is a channel request, of the
request it is sent in: each request says which of its channel requests
cancel, and what. This module is how the wire is told, so that a cancel
is acted on where it arrives and sent where a reader is let go of, by
one piece of logic for every request.

The rules:

1. **A cancel is explicit, and belongs to what it stops.** A request
   defines its own cancel, which ends its scope; a channel that can be
   stopped has a cancel of its own in the scope it lives in, which names
   it by its number. A channel with no cancel is not stopped apart from
   its scope. Nothing but a cancel, a finish or the connection's end
   stops a sender: a reader that reads no more says nothing, and its
   stream stays open.
2. **Two forms.** A scope's cancel is one byte, its tag
   (`Cancels.scope`). A channel's cancel is five: its tag, then the
   number of the channel it stops as its opener chose it, a `u32`,
   big-endian (`Cancels.channels`). Each is answered by a bare channel
   response finish.
3. **No room.** A cancel needs no room and never waits, as a finish does
   not: it is not counted against the scope's channel requests, and not
   filed in the queue they are read from.
4. **Acted on where it arrives.** The end that reads the connection
   recognizes it (`Cancels.recognize`) and ends what it stops then,
   whatever the request's handler is doing, and the finish of what was
   cancelled is sent, and nothing else on it.
5. **Nothing for what is over.** A cancel that names a scope or a
   channel that has ended, or that never was, is nothing.
6. **Sent on letting go.** A reader of a scope's answer, or of a
   channel's, that is let go of before the finish sends the cancel of
   what it read, where there is one: see `credit.Receiver.arm`.
7. **One way.** A client cancels what it asked for. No server sends its
   client a cancel of the wire's: where a server has no use for more of
   what its client streams to it, it goes on taking it, and the client
   stops at the outcome it is given. An endpoint whose server needs to
   stop an answer its client streams defines a request of its own for
   it, which is an ordinary channel request: it needs room, it is read
   by whoever serves the scope's asks, and none of these rules is about
   it.
"""

from __future__ import annotations

import struct
from collections.abc import Callable
from dataclasses import dataclass
from typing import Literal, TypeAlias

__all__ = [
    "ScopeCancel",
    "Tag",
    "Cancels",
    "Cancelled",
    "CancelledChannel",
    "NONE",
    "scope",
    "any",
    "channel_cancel",
    "channel_of",
    "Protocol",
    "none",
]


@dataclass(frozen=True, slots=True)
class Tag:
    """By the channel request whose payload leads with this tag."""

    tag: int


ScopeCancel: TypeAlias = Literal["none", "any"] | Tag
"""How a request's scope is cancelled: `"none"`, it is not (the request
answers once, or ends by other means); a `Tag`; or `"any"`, by any
channel request at all, the request defining no other, so its payload is
nothing."""


@dataclass(frozen=True, slots=True)
class CancelledChannel:
    """The channel of this number, in the numbering of the end that
    opened it, which is the end that sent the cancel."""

    channel: int


Cancelled: TypeAlias = Literal["scope"] | CancelledChannel
"""What a cancel stops: the scope it was sent in, or one channel."""


@dataclass(frozen=True, slots=True)
class Cancels:
    """What a request says of cancels: how its scope is cancelled, and
    the tags of the channel requests that cancel one of its channels,
    each beside the tag of the channel request that opens the channels
    it cancels. Read off a request's payload by its protocol's own
    table; see `Protocol`."""

    scope: ScopeCancel
    """The scope's own cancel."""
    channels: tuple[tuple[int, int], ...] = ()
    """Each channel a client may stop apart from its scope: the tag of
    the channel request that opens one, then the tag of the one that
    cancels it."""

    def with_channels(self, channels: tuple[tuple[int, int], ...]) -> Cancels:
        """The same, with these channels each cancelled by a channel
        request of its own: `(opens, cancels)` tags."""
        return Cancels(self.scope, channels)

    def recognize(self, payload: bytes) -> Cancelled | None:
        """Rule 4: whether a channel request's payload is one of this
        request's cancels, and what it stops.

        1. Under `"any"`, every payload is the scope's cancel.
        2. A payload that leads with the scope's cancel tag is the scope's
           cancel, whatever follows the tag.
        3. A payload that leads with a channel's cancel tag and carries
           the four bytes of a number after it cancels the channel of
           that number.
        4. Anything else is no cancel.
        """
        if self.scope == "any":
            return "scope"
        if not payload:
            return None
        first = payload[0]
        if isinstance(self.scope, Tag) and self.scope.tag == first:
            return "scope"
        if not [cancel for _, cancel in self.channels if cancel == first]:
            return None
        channel = channel_of(payload)
        return None if channel is None else CancelledChannel(channel)

    def of_scope(self) -> bytes | None:
        """The payload that cancels the scope, where the request has one."""
        if self.scope == "none":
            return None
        if self.scope == "any":
            return b""
        return bytes((self.scope.tag,))

    def of_channel(self, opening: bytes, channel: int) -> bytes | None:
        """The payload that cancels the channel `channel`, which the
        channel request `opening` opened, where such a channel has a
        cancel."""
        if not opening:
            return None
        for opens, cancel in self.channels:
            if opens == opening[0]:
                return channel_cancel(cancel, channel)
        return None


NONE = Cancels("none")
"""A request nothing of which is cancelled."""


def scope(tag: int) -> Cancels:
    """A request whose scope is cancelled by the channel request of tag
    `tag`, and none of whose channels is cancelled apart from it."""
    return Cancels(Tag(tag))


def any() -> Cancels:  # noqa: A001 - the Rust's name
    """A request whose scope is cancelled by any channel request."""
    return Cancels("any")


def channel_cancel(tag: int, channel: int) -> bytes:
    """A channel's cancel as its payload: `tag`, then the channel's
    number, `u32` big-endian."""
    return struct.pack(">BI", tag, channel)


def channel_of(payload: bytes) -> int | None:
    """The number a channel cancel carries after its tag; `None` for a
    payload too short to hold one."""
    if len(payload) < 5:
        return None
    return int.from_bytes(payload[1:5], "big")


Protocol: TypeAlias = Callable[[bytes], Cancels]
"""One protocol's table: what the request with this payload says of
cancels. Each of the three request vocabularies has one (the civilization's,
the provider's, the container proxy's) and a connection is opened with
its protocol's, at either end."""


def none(payload: bytes) -> Cancels:
    """The table of a connection no request of which is cancelled."""
    del payload
    return NONE
