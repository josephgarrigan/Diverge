"""What a server's response frame carries on a read scope's main
stream."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .... import _codec

__all__ = ["Frame", "FRAME", "Held", "HeldPlatforms", "ErrorVariant", "encode", "decode"]

_PLATFORMS: TypeAdapter[list[str]] = TypeAdapter(list[str])


class HeldPlatforms(Strict):
    """What a held carries: every platform of the image the provider can
    supply, each once, each a platform string: the platforms the
    caller's record of the image holds, where the image is the caller's
    in the Store; every platform the manifest names, where a registry
    serves it."""

    platforms: list[str]


class Held(Strict):
    """The provider can supply the image, and serves the scope. Tag `0`,
    then the platforms as a JSON array of strings."""

    held: HeldPlatforms


class ErrorVariant(Strict):
    """A failure: not an answer, but the absence of one. Tag `3`."""

    error: shared_error.Error


Frame = Held | Literal["not_found"] | Literal["unsupported"] | ErrorVariant
"""Held, or not found, or the word that the provider has no source to
look in, or that it could not: the answer to the scope's request.
Exactly one of these is the FIRST response on channel `0`. A payload
leads with one byte saying which (`0` `held`, `1` `not_found`, `2`
`unsupported`, `3` `error`) and the rest is the platforms' JSON for
`held`, the error's JSON for `error`, and nothing for the other two.

`held` keeps the scope open, every ask answered, until the caller's
cancel, the caller gone, or the caller reading no more; the others are
followed by the finish, no ask answered. An error is not a not found:
`not_found` is an answer, the provider looked and cannot supply the
image; an `error` is the absence of one, and a caller that treats the
two alike either gives up on an image it could have had or retries
forever against one it never will."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

HELD = 0
NOT_FOUND = 1
UNSUPPORTED = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the platforms' or the error's JSON, or nothing."""
    if isinstance(frame, Held):
        return tagged(HELD, json(frame.held.platforms))
    if isinstance(frame, ErrorVariant):
        return _codec.error_payload(ERROR, frame.error)
    return tagged(NOT_FOUND if frame == "not_found" else UNSUPPORTED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload; a tag that names no variant is
    `unexpected_tag`."""
    tag, rest = split_tag(data)
    if tag == HELD:
        return Held(held=HeldPlatforms(platforms=value_of(_PLATFORMS, rest)))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
