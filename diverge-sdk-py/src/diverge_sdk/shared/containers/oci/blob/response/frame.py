"""One piece of the blob being fetched."""

from __future__ import annotations

from diverge_sdk.wire.decode import content

__all__ = ["Frame", "encode", "decode"]

Frame = bytes
"""A piece of the blob's bytes, verbatim: no header, no tag, since the
ask named ONE blob. Every frame appends to what arrived before, and the
channel's finish is what says the blob is whole; no frame says "last
one". A short blob is caught by its digest, never by a count."""


def encode(frame: Frame) -> bytes:
    """A piece, as it is: the payload is the bytes and nothing else."""
    return bytes(frame)


def decode(data: bytes) -> Frame:
    """The bytes, as they are: every payload is a piece."""
    return content(bytes(data))
