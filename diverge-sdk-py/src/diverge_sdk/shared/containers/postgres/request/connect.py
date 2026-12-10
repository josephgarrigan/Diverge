"""Opening a connection: which one, and to which scope."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.container_proxy.inside.postgres import Scope
from diverge_sdk.wire.decode import DecodeError

__all__ = ["Connect", "ConnectError", "encode_connect", "decode_connect"]

_CONNECT_LEN = 5
"""The bytes a connect occupies: the id's four, the scope's one."""

_SCOPE_BYTES: tuple[Scope, ...] = ("instance", "template", "image")
"""The scope's byte, by index: `0` `instance`, `1` `template`, `2`
`image`."""


class ConnectError(DecodeError):
    """A postgres connect request that could not be read. A `DecodeError`
    of kind `body`, with one of two reasons in `reason`: `length`, a
    payload that was not five bytes, carrying however many there were in
    `value`; or `scope`, a scope byte that is none of the three, carrying
    the byte in `value`."""

    reason: Literal["length", "scope"]
    """Which of the two ways it failed."""

    value: int
    """How many bytes there were (`length`), or the scope byte
    (`scope`)."""

    def __init__(self, reason: Literal["length", "scope"], value: int) -> None:
        super().__init__("body")
        if reason == "length":
            message = f"postgres connect request is {value} bytes, not {_CONNECT_LEN}"
        else:
            message = f"postgres connect request names scope {value}, which is none of 0, 1 and 2"
        self.args = (message,)
        self.reason = reason
        self.value = value


class Connect(Model):
    """The opening half of a connection: the id it is called by, and the
    scope it reaches.

    The party that opens the first half carries this (the proxy to its
    server, the provider to its caller) with an id it minted and the
    scope the container's driver chose by the port it dialed; the other
    half quotes the id alone, as a `Postgres`: the scope is said once, by
    whoever opens the connection. The scope rides the opening half
    because nothing past the proxy reads a byte of the connection either:
    the driver names a database in its startup message too, but that is
    pgwire, which nothing on the way reads, and the port was the only
    place the container said which scope it meant. The caller takes the
    scope from here, never from the bytes."""

    connection_id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]
    """What this connection is called, chosen by the party that opened
    it."""

    scope: Scope
    """Which of the container's scopes the connection reaches."""


def encode_connect(value: Connect) -> bytes:
    """The id's four big-endian bytes, then the scope's one. Named for
    the type, because its module is flattened beside `Postgres`'s."""
    return value.connection_id.to_bytes(4, "big") + bytes((_SCOPE_BYTES.index(value.scope),))


def decode_connect(data: bytes) -> Connect:
    """Exactly five bytes, the scope byte one of the three, or the
    `ConnectError`."""
    if len(data) != _CONNECT_LEN:
        raise ConnectError("length", len(data))
    if data[4] >= len(_SCOPE_BYTES):
        raise ConnectError("scope", data[4])
    return Connect(connection_id=int.from_bytes(data[:4], "big"), scope=_SCOPE_BYTES[data[4]])
