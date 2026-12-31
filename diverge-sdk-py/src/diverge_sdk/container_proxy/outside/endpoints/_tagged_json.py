"""A scope-opening request as most of this wire writes one: its tag,
then the request as JSON.

Private: the codec every request frame of the proxy's scopes shares.
Each request states its own tag beside its frame, as the Rust does, and
the table in `client_request` is the only place they meet.
"""

from __future__ import annotations

from typing import Any, TypeVar

from pydantic import TypeAdapter

from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

__all__ = ["encode", "decode"]

T = TypeVar("T")


def encode(tag: int, value: Any, adapter: TypeAdapter[Any] | None = None) -> bytes:
    """The tag, then `value` as JSON (by `adapter` where it is a
    union)."""
    return tagged(tag, json(value, adapter))


def decode(tag: int, kind: type[T] | TypeAdapter[T], data: bytes) -> T:
    """The request out of its payload: the tag checked (a payload with
    none is `empty`, another request's is `unexpected_tag`) and the rest
    parsed as `kind`, which failing is `body`."""
    found, rest = split_tag(data)
    if found != tag:
        raise DecodeError("unexpected_tag", found)
    return value_of(kind, rest)
