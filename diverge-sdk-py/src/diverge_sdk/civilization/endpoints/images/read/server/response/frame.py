"""What a server's response frame carries on the civilization's read scope's
main stream."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Held", "HeldPlatforms", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]

_PLATFORMS: TypeAdapter[list[str]] = TypeAdapter(list[str])


class HeldPlatforms(Strict):
    """What a held carries."""

    platforms: list[str]
    """The platforms this source added: wanted, and carried by no
    earlier held on the scope."""


class Held(Strict):
    """A source can supply these platforms of the image, and the civilization
    serves the scope through it. Tag `0`, then the platforms as a JSON
    array of strings."""

    held: HeldPlatforms


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `5`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `6`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`.

    See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = Held | Literal["not_found"] | Literal["unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant | Literal["settled"]
"""Held, or not found, unauthorized, or the word that the civilization could
not: the answer to the scope's request, which is the question
whether the civilization can supply the image.

Exactly one of `Held`, `NotFound`, `Unauthorized` and `Error` is the
FIRST response on channel `0`. A payload leads with one byte saying
which - `0` for `Held`, `1` for
`NotFound`, `2` for
`Unauthorized`, `5` for
`UnauthorizedWithError`, `6` for
`UnauthorizedWithMessage`, `3` for
`Error`, `4` for `Settled` - and the
rest is the platforms' JSON for `Held`, the error's JSON for `Error`,
and nothing for the other three.

# A held scope's main stream

One or more `Held`, then exactly one `Settled`, then nothing until
the finish. The rules:

1. **Each held is what one source added.** The civilization asks every
   source at once. As each answers, the platforms it can supply
   that the request wants and that no earlier `Held` on this scope
   carried are sent in one `Held`; a source that adds none is let
   go and sends nothing. So with `a`, `b` and `c` wanted, a source
   holding `a` and `b` and a later one holding `b` and `c` are
   `Held` of `a` and `b`, then `Held` of `c`.
2. **Never a platform not wanted, never one twice.** The platforms
   of every `Held` on a scope are distinct, and each is one the
   request named. A request that named none wants any: its one
   `Held` carries every platform the first source can supply.
3. **Settled, once.** The civilization stops looking when every platform
   wanted has been sent, when every source has answered, or when
   the caller says `Enough`;
   it then sends `Settled`, and sends no `Held` after it.
4. **Asked on from the first held.** The scope answers channels as
   soon as its first `Held` is sent, through the sources kept so
   far.

| the scope | means |
|-----------|-------|
| `Held`, and stays open | a source the civilization asked can supply these platforms of the image, and the civilization answers every ask the caller opens on its channel through the sources it keeps |
| `NotFound`, then a finish | no source it asked can supply any platform wanted; no ask is answered |
| `Unauthorized`, then a finish | the account holds neither `read` over a provider nor `relay` over a civilization; nothing was asked |
| an `Error`, then a finish | it could not look; no ask is answered |

# Unauthorized

`Unauthorized`, tag `2`,
`UnauthorizedWithMessage`, tag `6`
and then the message, and
`UnauthorizedWithError`, tag `5`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case - `{"held":{"platforms":[...]}}`, `"settled"`,
`{"error":...}`. The wire is the tag byte and the payload, never
this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

HELD = 0
NOT_FOUND = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 5
UNAUTHORIZED_WITH_MESSAGE = 6
ERROR = 3
SETTLED = 4


def encode(frame: Frame) -> bytes:
    """A tag, then the platforms' or the error's JSON, or nothing."""
    if isinstance(frame, Held):
        return tagged(HELD, json(frame.held.platforms, _PLATFORMS))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    return tagged(SETTLED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the platforms' or the
    error's JSON, parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == HELD:
        return Held(held=HeldPlatforms(platforms=parse(_PLATFORMS, rest)))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == SETTLED:
        return "settled"
    raise DecodeError("unexpected_tag", tag)
