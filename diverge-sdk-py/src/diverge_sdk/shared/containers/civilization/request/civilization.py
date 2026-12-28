"""Which civilization connection a channel belongs to."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import DecodeError

__all__ = ["Civilization", "CivilizationError", "encode", "decode"]

_CONNECTION_ID_LEN = 4
"""The bytes a connection id occupies."""


class CivilizationError(DecodeError):
    """A civilization connection ask that could not be read: a payload that was not four bytes,
    carrying however many there were. A `DecodeError` of kind `body`."""

    length: int
    """How many bytes there were."""

    def __init__(self, length: int) -> None:
        super().__init__("body")
        self.args = (f"civilization connection ask is {length} bytes, not 4",)
        self.length = length


class Civilization(Model):
    """One civilization connection, by the id the proxy minted when the program
    dialed `/civilization`: what both halves of the pair carry, and the only
    thing that ties them together. See `containers.civilization` for the pair.

    Four bytes, the id big-endian, and nothing else: the id is unique
    among the connections the proxy has announced and the caller has
    not finished, and the proxy does not reuse one while either half is
    open."""

    connection_id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF)] = 0
    """The connection, by the id minted for it."""


def encode(value: Civilization) -> bytes:
    """Four big-endian bytes. No serialization, because a fixed-width
    integer does not need one."""
    return value.connection_id.to_bytes(_CONNECTION_ID_LEN, "big")


def decode(data: bytes) -> Civilization:
    """Exactly four bytes, or the `CivilizationError`."""
    if len(data) != _CONNECTION_ID_LEN:
        raise CivilizationError(len(data))
    return Civilization(connection_id=int.from_bytes(data, "big"))
