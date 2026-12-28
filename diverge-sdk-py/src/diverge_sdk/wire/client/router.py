"""The read loop: frames in, and off to whoever registered for them."""

from __future__ import annotations

from ..connection import Connection
from ..credit import Kind, Receiver, Window, file
from ..frame.error import HEADER_LEN, split_header
from ..frame.kind import AUTH, CHANNEL_REQUEST, CHANNEL_RESPONSE, CHANNEL_RESPONSE_FINISH, CREDIT, RESPONSE, RESPONSE_FINISH
from .registration import Registry

__all__ = ["InvalidAuthorize", "Router"]


class InvalidAuthorize(Exception):
    """A token arrived after the handshake: what `Router.run` returns
    instead of ending cleanly. Each end sends one token, in the handshake
    done before the router existed; a far end presenting another is
    disagreeing about what the handshake is, and routing stopped where
    the disagreement started."""

    def __init__(self) -> None:
        super().__init__("a token arrived after the handshake")


def _filed(receiver: Receiver[bytes] | None, data: bytes) -> bool:
    """File a frame (rule 7 of `wire.credit`): `False` if its receiver
    was full."""
    return file(receiver, data) is None


class Router:
    """One connection's inbound half. Reads frames and forwards each one
    WHOLE, header included, to the receiver its scope and channel name: a
    response or its finish to the scope's own, a channel request the
    server opens to the scope's request receiver (its window made first,
    for whoever answers it), and a channel response or its finish to the
    channel this end opened. A credit gives room to the window it names;
    one of a kind this revision does not know is nothing. A frame whose
    scope or channel is not open is dropped, as is a runt; an auth frame
    after the handshake ends the loop, with `InvalidAuthorize`; a frame
    that finds its receiver full broke the credit rules and ends the
    connection. Every frame read is counted, decoded or not (see
    `traffic.Meter`), and a scope's finish takes the scope out of the
    count of those open. Told that the connection is being closed (see
    `SocketHandle.close`), the loop reads nothing more and ends. However
    the loop ends, every receiver ends and every window ends: a send
    that waits for room on a connection that is over returns.

    No cancel arrives at a client (rule 7 of `wire.cancel`), so every
    channel request a server sends is filed."""

    __slots__ = ("_connection", "_registry")

    def __init__(self, connection: Connection, registry: Registry) -> None:
        self._connection = connection
        self._registry = registry

    async def run(self) -> InvalidAuthorize | None:
        """Read until the connection ends, or is closed: `None`, or
        `InvalidAuthorize` for a token after the handshake."""
        try:
            while True:
                data = await self._connection.frames.recv()
                # Told to close: what arrived before the word is not read.
                if data is None or self._registry.closing:
                    return None
                self._registry.meter.read(len(data))
                if len(data) < HEADER_LEN:
                    continue
                header = split_header(data)
                kind, scope, channel = header.type, header.scope, header.channel
                if kind == AUTH:
                    self._connection.close()
                    return InvalidAuthorize()
                entry = self._registry.get(scope)
                if entry is None:
                    continue
                filed = True
                if kind == RESPONSE:
                    filed = _filed(entry.response_receiver, data)
                elif kind == RESPONSE_FINISH:
                    filed = _filed(entry.response_receiver, data)
                    self._registry.close_scope(scope)
                    self._registry.meter.closed()
                elif kind == CHANNEL_REQUEST:
                    entry.answers[channel] = Window()
                    filed = _filed(entry.request_receiver, data)
                elif kind == CHANNEL_RESPONSE:
                    filed = _filed(entry.channels.get(channel), data)
                elif kind == CHANNEL_RESPONSE_FINISH:
                    filed = _filed(entry.channels.get(channel), data)
                    self._registry.close_channel(scope, channel)
                elif kind == CREDIT:
                    credit = Kind.of(header.payload[0] if header.payload else None)
                    if credit is Kind.REQUESTS:
                        entry.asked.apply(credit)
                    elif credit is Kind.RESPONSES:
                        window = entry.answers.get(channel)
                        if window is not None:
                            window.apply(credit)
                if not filed:
                    self._connection.close()
                    return None
        finally:
            self._registry.close_all()
