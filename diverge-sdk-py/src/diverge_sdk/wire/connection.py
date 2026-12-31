"""One connection, incoming or outgoing.

What goes out is binary, always, and what comes in is read as whole
messages. Pings and pongs are the WebSocket library's business, and a
text message, which this protocol has none of, is skipped rather than
reported. A close and the end of the stream are the same thing: the
connection is over, so every scope on it is over.

Which end dialled is a fact about the transport and not about the
protocol: a client may be dialled into and a server may dial, and the
frames are the same frames whichever way round it went. The one place
it shows is the handshake, where the end that dialled is the connector.
So one type carries any transport, under either half: a WebSocket this
end dialled (`open`), one a listener accepted (`carried`, from the
adapter that listens), or a connection carried inside this program with
no transport at all (`local`).
"""

from __future__ import annotations

import asyncio
from collections.abc import AsyncIterable
from dataclasses import dataclass
from typing import TYPE_CHECKING, Literal, Protocol

from diverge_sdk import MAX_MESSAGE_SIZE
from .credit import Receiver
from .seal import Broken, Seal

if TYPE_CHECKING:
    from websockets.asyncio.connection import Connection as WebSocket

__all__ = ["Connection", "Error", "ErrorKind", "Carrier", "Carried", "Outgoing"]

ErrorKind = Literal["open", "closed", "send"]
"""Why a socket could not be opened or written."""


class Error(Exception):
    """The transport failing: a socket that would not open, a connection
    already over, or a message the transport refused to carry. Only the
    transport: nothing a peer can put in a message reaches here; a
    payload this end cannot read is a payload, and what it means is
    decided further up."""

    kind: ErrorKind
    """Which."""

    def __init__(self, kind: ErrorKind) -> None:
        super().__init__(
            {
                "open": "the socket could not be opened",
                "closed": "the socket is closed",
                "send": "the socket refused the message",
            }[kind]
        )
        self.kind = kind


class Carrier(Protocol):
    """What carries a connection's messages out: whatever transport is
    under it. `send` writes one whole binary message, and raises when the
    transport refuses it; `close` ends the transport."""

    @property
    def open(self) -> bool:
        """Whether a message can still be written."""
        ...

    async def send(self, data: bytes) -> None:
        """One whole binary message out."""
        ...

    async def close(self) -> None:
        """End the transport."""
        ...


class Outgoing(Protocol):
    """Where a connection carried inside this program sends: each whole
    message handed on, and a close, the peer's end."""

    def send(self, data: bytes) -> None:
        """One whole message to the peer; raises where the peer is gone."""
        ...

    def close(self) -> None:
        """The peer's end of this connection."""
        ...


@dataclass(frozen=True, slots=True)
class Carried:
    """A connection over a carrier, and the two things the transport's
    adapter tells it: each whole binary message that arrives (`arrive`),
    and the transport's end, however it ended (`end`)."""

    connection: Connection
    """The connection."""

    def arrive(self, message: bytes) -> None:
        """One whole binary message arrived."""
        self.connection._arrive(message)  # pyright: ignore[reportPrivateUsage]

    def end(self) -> None:
        """The transport ended: closed, errored, or gone."""
        self.connection._end()  # pyright: ignore[reportPrivateUsage]


_CLOSE = object()


class _WebSocketCarrier:
    """A `websockets` connection as a carrier."""

    __slots__ = ("_socket",)

    def __init__(self, socket: WebSocket) -> None:
        self._socket = socket

    @property
    def open(self) -> bool:
        from websockets.protocol import State

        return self._socket.state is State.OPEN

    async def send(self, data: bytes) -> None:
        await self._socket.send(data)

    async def close(self) -> None:
        await self._socket.close()


class _LocalCarrier:
    """An in-program peer as a carrier."""

    __slots__ = ("_outgoing", "_open")

    def __init__(self, outgoing: Outgoing) -> None:
        self._outgoing = outgoing
        self._open = True

    @property
    def open(self) -> bool:
        return self._open

    async def send(self, data: bytes) -> None:
        self._outgoing.send(data)

    async def close(self) -> None:
        if self._open:
            self._open = False
            self._outgoing.close()


class Connection:
    """A connection, however it was made: binary frames out through
    `send`, binary frames in through `frames`, which ends when the
    connection does.

    Once sealed (the handshake's last act) every frame crosses the
    transport encrypted:

    1. A frame sent is sealed under this end's direction, and a message
       received is opened under the other end's, each under the count of
       the messages its direction carried before it (see `seal.Seal`).
    2. Sealing happens as `send` is called and opening as a message
       arrives, both synchronously, so frames leave and reach `frames`
       in the order they were sent; a writer task puts them onto the
       transport in that order.
    3. A message that does not open closes the connection, and `frames`
       ends.

    The Rust's `Sealed` variant is this same object once `seal` is
    called: `sealed` hands it back.
    """

    def __init__(self, carrier: Carrier) -> None:
        """A connection over `carrier`; see `carried` for the adapter's
        end of it. Made inside a running event loop: its writer is a
        task of that loop."""
        self._carrier = carrier
        self._frames: Receiver[bytes] = Receiver()
        self._sealed: tuple[Seal, Seal] | None = None
        self._sealing: tuple[Seal, Seal] | None = None
        self._ended = False
        self._closing = False
        self._outgoing: asyncio.Queue[bytes | object] = asyncio.Queue()
        self._writer = asyncio.get_running_loop().create_task(self._write())
        self._reader: asyncio.Task[None] | None = None
        self._remote: str | None = None

    @staticmethod
    def carried(carrier: Carrier) -> Carried:
        """A connection over `carrier`, for the adapter of a transport
        this module does not name to feed: `arrive` each whole binary
        message, `end` once the transport is over."""
        return Carried(Connection(carrier))

    @staticmethod
    def local(incoming: AsyncIterable[bytes], outgoing: Outgoing) -> Connection:
        """A connection carried inside this program: every message the
        peer sends arrives on `incoming`, whole, and every message sent
        goes to `outgoing`, whole. It ends as a socket ends: `incoming`
        ending is the peer gone, and `outgoing.send` raising is a write
        that failed."""
        carrier = _LocalCarrier(outgoing)
        carried = Connection.carried(carrier)

        async def read() -> None:
            try:
                async for message in incoming:
                    carried.arrive(message)
            finally:
                carrier._open = False  # pyright: ignore[reportPrivateUsage]
                carried.end()

        carried.connection._reader = asyncio.get_running_loop().create_task(read())
        return carried.connection

    @staticmethod
    def socket(socket: WebSocket) -> Connection:
        """A `websockets` connection, dialled or accepted, as a
        `Connection`: binary messages in, whole, in order (text skipped),
        binary messages out, and the socket's close or failure its end.
        `wait_closed` is the reading's end."""
        carried = Connection.carried(_WebSocketCarrier(socket))

        async def read() -> None:
            from websockets.exceptions import ConnectionClosed

            try:
                async for message in socket:
                    if isinstance(message, bytes):
                        carried.arrive(message)
            except ConnectionClosed:
                pass
            finally:
                carried.end()

        connection = carried.connection
        remote: object = socket.remote_address
        if isinstance(remote, tuple) and remote:
            host: object = remote[0]  # pyright: ignore[reportUnknownVariableType]
            if isinstance(host, str):
                connection._remote = host.removeprefix("::ffff:")
        connection._reader = asyncio.get_running_loop().create_task(read())
        return connection

    def remote_address(self) -> str | None:
        """The IP address of the other end, where the transport says it:
        a socket's, without the IPv4-mapped prefix a dual-stack socket
        gives it; `None` for a transport that will not say."""
        return self._remote

    @staticmethod
    async def open(url: str) -> Connection:
        """Dial `url` and wait until the socket is open. No deadline, no
        keepalive, no compression and no proxy: a socket that cannot be
        made is the `open` error, with what the library said as its
        cause. Messages of any size are taken, since a frame of content
        is `CHUNK_SIZE` and its header."""
        from websockets.asyncio.client import connect

        try:
            socket = await connect(
                url,
                compression=None,
                proxy=None,
                open_timeout=None,
                ping_interval=None,
                ping_timeout=None,
                close_timeout=None,
                max_size=MAX_MESSAGE_SIZE,
                max_queue=None,
            )
        except Exception as cause:
            raise Error("open") from cause
        return Connection.socket(socket)

    def _arrive(self, message: bytes) -> None:
        """One whole message from the transport: rules 1 and 3."""
        if self._ended:
            return
        sealed = self._sealed
        if sealed is None:
            self._frames.push(message)
            # The last message in the clear: everything after it is sealed.
            if self._sealing is not None:
                self._sealed, self._sealing = self._sealing, None
            return
        try:
            opened = sealed[1].open(message)
        except Broken:
            self._frames.end()
            self.close()
            return
        self._frames.push(opened)

    def _end(self) -> None:
        """The connection's end, from either side: the writer closes the
        transport behind what was already sent, and `frames` ends."""
        if not self._closing:
            self._closing = True
            self._outgoing.put_nowait(_CLOSE)
        if not self._ended:
            self._ended = True
            self._frames.end()

    def seal(self, send: Seal, receive: Seal) -> None:
        """Seal the connection from here on: `send` this end's direction,
        `receive` the other end's. The handshake's last act, made with no
        await between it and the last frame sent in the clear."""
        self._sealed = (send, receive)

    def seal_after_next(self, send: Seal, receive: Seal) -> None:
        """Seal the connection once ONE more message has arrived in the
        clear: that message is read as it is, and every message after it,
        in either direction, is sealed. What the connectee of a handshake
        does before it reads the connector's proof, the last frame in the
        clear: the transport may deliver the proof and the sealed frames
        behind it before any reader of the proof could seal."""
        self._sealing = (send, receive)

    def sealed(self, send: Seal, receive: Seal) -> Connection:
        """This connection, sealed from here on, as the Rust's `sealed`
        hands it back: the same object."""
        self.seal(send, receive)
        return self

    @property
    def frames(self) -> Receiver[bytes]:
        """Every binary message, in order, until the connection ends."""
        return self._frames

    def send(self, data: bytes) -> None:
        """One frame out, after every frame sent before it. A connection
        over, or a transport not open, is the `closed` error. On a sealed
        connection the frame is sealed first; one that cannot be sealed
        closes the connection, since the count it took is spent, and is
        the `send` error."""
        if self._ended or self._closing or not self._carrier.open:
            raise Error("closed")
        sealed = self._sealed
        if sealed is not None:
            try:
                data = sealed[0].seal(data)
            except Broken as cause:
                self.close()
                raise Error("send") from cause
        self._outgoing.put_nowait(data)

    async def _write(self) -> None:
        """The writer: every message onto the transport in the order it
        was sent, and the transport closed behind them. A write that
        fails closes the transport: the connection is over."""
        while True:
            item = await self._outgoing.get()
            if item is _CLOSE:
                break
            assert isinstance(item, bytes)
            try:
                await self._carrier.send(item)
            except Exception:
                break
        try:
            await self._carrier.close()
        except Exception:
            pass

    def close(self) -> None:
        """Close the connection; every scope on it is over. What was sent
        before the close leaves first: the transport closes behind it, as
        a socket's close frame follows the messages written before it."""
        self._end()

    async def wait_closed(self) -> None:
        """Wait until the transport has ended: its reading done, where
        this module reads it, and its writer closed."""
        if self._reader is not None:
            await asyncio.shield(self._reader)
        await asyncio.shield(self._writer)
