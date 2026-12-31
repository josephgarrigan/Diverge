"""What a prove ask names."""

from __future__ import annotations

import re
from typing import Annotated, Any

from pydantic import Field, PlainSerializer, PlainValidator, ValidationInfo

from diverge_sdk._model import Model, is_none
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "Nonce", "encode", "decode"]

_HEX = re.compile(r"[0-9a-fA-F]{64}")


def _nonce(value: Any, info: ValidationInfo) -> bytes:
    if isinstance(value, str) and _HEX.fullmatch(value):
        return bytes.fromhex(value)
    if isinstance(value, (bytes, bytearray)) and info.mode == "python" and len(value) == 32:  # pyright: ignore[reportUnknownArgumentType]
        return bytes(value)  # pyright: ignore[reportUnknownArgumentType]
    raise ValueError("a nonce is 64 hexadecimal characters")


Nonce = Annotated[bytes, PlainValidator(_nonce), PlainSerializer(lambda nonce: nonce.hex(), return_type=str)]
"""Thirty-two bytes, written as 64 hexadecimal characters: lowercase as
written, either case as read."""


class Request(Model):
    """The platform and the nonce: everything the proof is computed over
    that the answering side does not already hold. The image is not
    among them: it is the one the scope carrying the ask names."""

    platform: str | None = Field(default=None, exclude_if=is_none)
    """When the digest of the scope's image names an index, the digest
    of the one manifest in it whose image is meant, `<algorithm>:<hex>`;
    absent when it names an image manifest."""
    nonce: Nonce
    """The nonce: 32 bytes, fresh, chosen by the asking side for this
    ask alone."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it: the tag that says which ask
    belongs to whichever frame carries it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The ask out of its JSON, with nothing in front of it: what a side
    answering the ask reads."""
    return value_of(Request, data)
