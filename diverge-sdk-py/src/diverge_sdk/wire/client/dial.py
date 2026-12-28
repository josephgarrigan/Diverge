"""A civilization, dialled."""

from __future__ import annotations

import asyncio
from ipaddress import IPv4Address, IPv6Address, ip_address
from typing import Literal

from ..cancel import Protocol
from ..connection import Connection
from ..handshake import Authenticator, Peer, connect
from .router import InvalidAuthorize
from .socket_handle import SocketHandle

__all__ = ["DialError", "DialErrorKind", "dial", "url"]

DialErrorKind = Literal["dial", "handshake"]
"""Why `dial` made no connection: no socket, or a handshake that did not
complete."""


class DialError(Exception):
    """Why `dial` made no connection. `dial`: the socket could not be
    made (the address did not resolve, nothing listens there, or the
    WebSocket upgrade was refused). `handshake`: the socket was made and
    the handshake did not complete (this end had no token, the civilization
    closed, or its answer was not accepted). The cause is the
    `connection.Error` or the `handshake.Error` that said so."""

    kind: DialErrorKind
    """Which."""

    def __init__(self, kind: DialErrorKind, why: str) -> None:
        super().__init__(
            f"the civilization could not be dialled: {why}" if kind == "dial" else f"the handshake did not complete: {why}"
        )
        self.kind = kind


def url(address: str) -> str:
    """The URL for `address`: the address itself when it carries a
    scheme (`wss://civilization.example/`), and otherwise `ws://` in front of
    it and `/` behind. The civilization accepts the upgrade at any path."""
    return address if "://" in address else f"ws://{address}/"


def _peer_ip(connection: Connection) -> IPv4Address | IPv6Address:
    """The peer's address, off the socket under the connection, for the
    authenticator to judge the civilization's token by; the unspecified
    address for a socket that will not say."""
    remote = connection.remote_address()
    if remote is not None:
        try:
            return ip_address(remote)
        except ValueError:
            pass
    return IPv4Address("0.0.0.0")


async def dial(
    address: str, authenticator: Authenticator, protocol: Protocol
) -> tuple[SocketHandle, asyncio.Task[InvalidAuthorize | None], Peer]:
    """The civilization at `address` dialled, the handshake done as its
    connector (this end's token presented and its key proven, the
    civilization's own token verified and the civilization held to the key it names,
    both through `authenticator`), the connection sealed, and split: the
    handle every request is put on, the router's run (the read loop,
    already running as a task, whose completion is the connection's end
    however it ended), and the civilization, verified. A socket that could not
    be made, or a handshake that did not complete, is the `DialError` of
    that kind, the socket closed.

    `protocol` is what each request the connection carries says of
    cancels (see `wire.cancel`): for a civilization, `civilization.endpoints.cancels`.
    It arms every reader the handle gives back with the cancel it sends
    when it is let go of."""
    try:
        connection = await Connection.open(url(address))
    except Exception as cause:
        raise DialError("dial", str(cause.__cause__ or cause)) from cause
    try:
        handshook = await connect(connection, authenticator, _peer_ip(connection))
    except BaseException as cause:
        # A failed handshake is a close and nothing else, in either
        # direction.
        connection.close()
        if isinstance(cause, Exception):
            raise DialError("handshake", str(cause)) from cause
        raise
    handle, router = SocketHandle.open(handshook.connection, protocol)
    run = asyncio.get_running_loop().create_task(router.run())
    return handle, run, handshook.peer
