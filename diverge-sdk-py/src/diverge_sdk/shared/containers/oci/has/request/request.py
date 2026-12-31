"""Asking whether an image is held."""

from __future__ import annotations

from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]

Request = Image
"""The image, as the run request named it (its digest, and the
references under which its bytes may be fetched) and deliberately
nothing else: the name the caller holds the image under is the caller's
to answer. Transparent: exactly the `Image`'s JSON, with nothing around
it, the same value the provider endpoint `images::read` takes."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it: the tag that says which
    request this is belongs to whichever frame carries it."""
    return json(request)


def decode(data: bytes) -> Request:
    """A request out of its JSON."""
    return value_of(Image, data)
