"""The frames a family encodes for the shared machinery."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from typing import TypeVar

from diverge_sdk.shared import error as shared_error

__all__ = ["Encoders", "encoded"]

T = TypeVar("T")


@dataclass(frozen=True, slots=True)
class Encoders:
    """Four encoders a scope's `execute` hands the shared serving loop,
    because each family's channel frames are a type of its own,
    byte-identical to its siblings' but not the same type.

    Every function answers `None` when the frame would not encode, which
    the machinery treats as an answer it cannot give: a Postgres dial
    declined, a write ended without its content."""

    civilization_half: Callable[[int], bytes | None]
    """The caller's half of a civilization connection, by the id the provider
    announced: the family's own channel request."""
    postgres_half: Callable[[int], bytes | None]
    """The caller's half of a database connection: the family's
    `postgres` channel request."""
    write_body: Callable[[bytes], bytes | None]
    """One piece of a write's content: the family's `write_bytes` body
    channel response."""
    write_error: Callable[[shared_error.Error], bytes | None]
    """A write's content ending in failure: the family's `write_bytes`
    error channel response."""


def encoded(encode: Callable[[T], bytes], frame: T) -> bytes | None:
    """One frame's bytes, or `None` for one that would not encode."""
    try:
        return encode(frame)
    except Exception:
        return None
