"""What a server's response frame carries for an image push."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .added import Added
from .blob import Blob
from .exists import Exists
from .pushed import Pushed

__all__ = ["Frame", "FRAME", "BlobVariant", "AddedVariant", "PushedVariant", "ExistsVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class BlobVariant(Strict):
    """A blob pulled from the client and verified. Tag `0`."""

    blob: Blob


class AddedVariant(Strict):
    """Some of the platforms named are now held. Tag `12`. See `Added`."""

    added: Added


class PushedVariant(Strict):
    """The image is in the civilization's Store on the provider. Tag `1`."""

    pushed: Pushed


class ExistsVariant(Strict):
    """The civilization already owns the digest there, holding every platform
    named, and nothing moved. Tag `2`."""

    exists: Exists


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `13`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `14`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure, in the civilization's words or the provider's. Tag `10`."""

    error: shared_error.Error


Frame = BlobVariant | AddedVariant | PushedVariant | ExistsVariant | Literal["insufficient_capacity"] | Literal["unavailable"] | Literal["proof_failed"] | Literal["malformed"] | Literal["unsupported"] | Literal["unauthorized"] | Literal["not_found"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant | Literal["platform_not_found"]
"""A blob pulled, or the one answer that ends the push.

A push is a stream with an end: zero or more `Blob`
frames, one per blob the provider pulled from its caller, and zero
or more `Added` frames, one per push to the provider
that ended with its platforms held, in the order they happen; then
exactly one of the others; then the finish, and nothing after it.
The rules:

1. **Asked first.** A request the caller's authorizer refuses is
   answered `Unauthorized`, and a provider the
   civilization keeps no record of `NotFound`, with
   nothing before either: nothing was asked of the provider.
2. **Then the provider's own answers, relayed.**
   `Pushed`: the image is in the civilization's Store on
   the provider. `Exists`: the civilization owned the
   digest there already, and nothing moved.
   `InsufficientCapacity`: the Store
   has no room, by the sizes the manifest declares.
   `Unavailable`: no registry the provider
   uses serves the image, and the client did not supply all of it.
   `ProofFailed`: the client supplied the
   image and did not prove it holds it.
   `Malformed`: the image is not one the
   provider takes. `Unsupported`: the provider
   has no Store. After each of the five refusals nothing is owned.
3. **Or a failure.** `Error`: the provider is not
   connected, or the exchange broke.

A payload leads with one byte saying which, and the rest is that
variant's own JSON; a bare answer carries nothing after its tag.

# Unauthorized

`Unauthorized`, tag `8`,
`UnauthorizedWithMessage`, tag `14`
and then the message, and
`UnauthorizedWithError`, tag `13`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BLOB = 0
PUSHED = 1
EXISTS = 2
INSUFFICIENT_CAPACITY = 3
UNAVAILABLE = 4
PROOF_FAILED = 5
MALFORMED = 6
UNSUPPORTED = 7
UNAUTHORIZED = 8
UNAUTHORIZED_WITH_ERROR = 13
UNAUTHORIZED_WITH_MESSAGE = 14
NOT_FOUND = 9
ERROR = 10
PLATFORM_NOT_FOUND = 11
ADDED = 12


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, BlobVariant):
        return tagged(BLOB, json(frame.blob))
    if isinstance(frame, AddedVariant):
        return tagged(ADDED, json(frame.added))
    if isinstance(frame, PushedVariant):
        return tagged(PUSHED, json(frame.pushed))
    if isinstance(frame, ExistsVariant):
        return tagged(EXISTS, json(frame.exists))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "insufficient_capacity":
        return tagged(INSUFFICIENT_CAPACITY)
    if frame == "unavailable":
        return tagged(UNAVAILABLE)
    if frame == "proof_failed":
        return tagged(PROOF_FAILED)
    if frame == "malformed":
        return tagged(MALFORMED)
    if frame == "unsupported":
        return tagged(UNSUPPORTED)
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    return tagged(PLATFORM_NOT_FOUND)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == BLOB:
        return BlobVariant(blob=parse(Blob, rest))
    if tag == ADDED:
        return AddedVariant(added=parse(Added, rest))
    if tag == PUSHED:
        return PushedVariant(pushed=parse(Pushed, rest))
    if tag == EXISTS:
        return ExistsVariant(exists=parse(Exists, rest))
    if tag == INSUFFICIENT_CAPACITY:
        return "insufficient_capacity"
    if tag == UNAVAILABLE:
        return "unavailable"
    if tag == PROOF_FAILED:
        return "proof_failed"
    if tag == MALFORMED:
        return "malformed"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == PLATFORM_NOT_FOUND:
        return "platform_not_found"
    raise DecodeError("unexpected_tag", tag)
