"""A write's content, arriving."""

from __future__ import annotations

from diverge_sdk.wire.decode import content

from typing import TypeAlias

__all__ = ["Frame", "encode", "decode"]

Frame: TypeAlias = bytes
"""A piece of the file being written: bytes and nothing else, no tag,
because there is nothing here to discriminate. This is the CONTENT, and
content is the same content wherever a write happens.

Failing is not this type's business: the endpoints that allow a
failure wrap this in an enum of their own, as every `containers` scope
does. It ends with a finish, and only with a finish."""


def encode(frame: bytes) -> bytes:
    """The bytes, as they are."""
    return frame


def decode(data: bytes) -> bytes:
    """The bytes, as they are."""
    return content(data)
