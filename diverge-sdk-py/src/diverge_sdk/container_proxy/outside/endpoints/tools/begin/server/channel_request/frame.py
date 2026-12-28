"""What a server's channel request frame carries for a tool container
begin."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.postgres.request import connect as connect_request
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Postgres", "Civilization", "encode", "decode"]


class Postgres(Strict):
    """The proxy's half of a database connection the container's driver
    opened. Tag `0`. An id the proxy minted, and the scope whose listener
    the driver dialled. What comes back is everything
    the database says; the server opens the other half, or declines by
    finishing this one with nothing before it. See
    `shared.containers.postgres`."""

    postgres: connect_request.Connect


class Civilization(Strict):
    """A civilization connection the program opened, by the id the proxy minted.
    Tag `1`. This half is the proxy's own. What comes back on it is
    everything the CIVILIZATION says, as `civilization.server.Frame`s; its finish is
    the connection closed, and an empty finish is the connection
    declined. See `shared.containers.civilization` for the pair."""

    civilization: civilization_request.Civilization


Frame = Postgres | Civilization
"""What the proxy asks the server for once a tool container has begun. A
payload leads with one byte saying which (`0` `Postgres`, `1` `Civilization`)
and the rest is that variant's own bytes.

Two: everything a tool container asks of the world outside (its database
connections, its civilization connection) which the server relays to the
caller as the provider protocol's own channel requests. No tool call
outward: a tool container makes none, and a proxy serving one answers
its program's MCP client with an error; an agent container's begin has
those asks beside these two."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_POSTGRES = 0
_CIVILIZATION = 1


def encode(frame: Frame) -> bytes:
    """The tag, then the ask's own bytes: a connect's five, a civilization
    connection's id four."""
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, connect_request.encode_connect(frame.postgres))
    return tagged(_CIVILIZATION, civilization_request.encode(frame.civilization))


def decode(data: bytes) -> Frame:
    """An ask out of its payload."""
    tag, rest = split_tag(data)
    if tag == _POSTGRES:
        return Postgres(postgres=connect_request.decode_connect(rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
