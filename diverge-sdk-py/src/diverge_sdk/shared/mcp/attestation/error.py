"""Why a `_meta` is not what the civilization attests."""

from __future__ import annotations

from typing import Literal

from ..meta import KEY

__all__ = ["Error", "ErrorKind"]

ErrorKind = Literal["missing", "invalid"]
"""Which of the two."""


class Error(Exception):
    """A `_meta` read as what the civilization attests, and found otherwise:
    `missing`, `KEY` is not there; `invalid`, `KEY` is there and its
    value is not the attestation the reader is for (the other side's
    kind, or not the type at all), with pydantic's error as the
    cause."""

    kind: ErrorKind
    """Which."""

    def __init__(self, kind: ErrorKind) -> None:
        super().__init__(
            f"`_meta` has no `{KEY}`"
            if kind == "missing"
            else f"`_meta`'s `{KEY}` is not what this side is attested"
        )
        self.kind = kind
