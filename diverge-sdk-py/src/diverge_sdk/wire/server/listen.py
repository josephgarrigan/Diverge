"""Where the server half listens: WebSocket upgrades accepted, each made
a connection, handshaken as its connectee, and handed over as a session.

The Rust leaves listening to its host (an axum server upgrades, and
hands the socket to `Connection::Incoming`); this module is that host
for a Python program, on `websockets`, so that a Python program can
serve the protocol as well as speak it.
"""

from __future__ import annotations

from collections.abc import Callable
from ipaddress import IPv4Address, IPv6Address, ip_address

from diverge_sdk import MAX_MESSAGE_SIZE
from ..cancel import Protocol
from ..connection import Connection
from ..handshake import Authenticator, Peer, accept
from .session import Session

__all__ = ["Listening", "listen"]


class Listening:
    """A listener that is listening."""

    __slots__ = ("port", "_server")

    def __init__(self, port: int, server: object) -> None:
        self.port = port
        """The port bound."""
        self._server = server

    async def close(self) -> None:
        """Stop listening, and close every connection still open."""
        from websockets.asyncio.server import Server

        assert isinstance(self._server, Server)
        self._server.close()
        await self._server.wait_closed()


def _address(connection: Connection) -> IPv4Address | IPv6Address:
    remote = connection.remote_address()
    if remote is not None:
        try:
            return ip_address(remote)
        except ValueError:
            pass
    return IPv4Address("0.0.0.0")


async def listen(
    port: int,
    protocol: Protocol,
    authenticator: Authenticator,
    serve: Callable[[Session, Peer], None],
    host: str | None = None,
    refused: Callable[[BaseException, IPv4Address | IPv6Address], None] | None = None,
) -> Listening:
    """Listen for connections on `port` (`0` for one the system chooses,
    which `Listening.port` then says) at `host` (every interface when
    `None`), at any path. Each upgrade is made a connection; its
    handshake is made as the connectee through `authenticator`, the
    client's address being what the socket says; one that does not
    complete is closed, nothing more is said to it, and `refused` is told
    why, for the log. One that does is handed to `serve` as a `Session`
    on the sealed connection, beside the client it is with, with
    `protocol` its table of cancels; the socket stays open until the
    connection ends. No deadline, keepalive or compression, and messages
    of any size, as `Connection.open` dials."""
    from websockets.asyncio.server import ServerConnection, serve as serving

    async def handler(socket: ServerConnection) -> None:
        connection = Connection.socket(socket)
        address = _address(connection)
        try:
            handshook = await accept(connection, authenticator, address)
        except Exception as error:
            connection.close()
            if refused is not None:
                refused(error, address)
            await connection.wait_closed()
            return
        serve(Session(handshook.connection, protocol), handshook.peer)
        await connection.wait_closed()

    server = await serving(
        handler,
        host,
        port,
        compression=None,
        open_timeout=None,
        ping_interval=None,
        ping_timeout=None,
        close_timeout=None,
        max_size=MAX_MESSAGE_SIZE,
        max_queue=None,
    )
    bound = port
    for sock in server.sockets:
        bound = int(sock.getsockname()[1])
        break
    return Listening(bound, server)
