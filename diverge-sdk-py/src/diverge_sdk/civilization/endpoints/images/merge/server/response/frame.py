"""What a server's response frame carries for an images merge."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.images.publish.server.response.merged import Merged
from diverge_sdk.civilization.endpoints.images.push.server.response.added import Added
from diverge_sdk.civilization.endpoints.images.push.server.response.blob import Blob
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "BlobVariant", "AddedVariant", "MergedVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class BlobVariant(Strict):
    """A blob was pulled onto the provider. Tag `0`."""

    blob: Blob


class AddedVariant(Strict):
    """A set of platforms landed in the Store there. Tag `1`."""

    added: Added


class MergedVariant(Strict):
    """The image is in the Store: the merge's end. Tag `2`."""

    merged: Merged


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `13`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `14`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure, in the civilization's words or the provider's. Tag `12`."""

    error: shared_error.Error


Frame = BlobVariant | AddedVariant | MergedVariant | Literal["unauthorized"] | Literal["not_found"] | Literal["unsupported"] | Literal["unavailable"] | Literal["platform_repeated"] | Literal["platform_not_found"] | Literal["insufficient_capacity"] | Literal["proof_failed"] | Literal["malformed"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""What happened, as it happened, or the one answer that ends the
merge.

A merge is a stream with an end: zero or more
`Blob` and `Added`, as the images are
brought onto the provider, then exactly one of the others, then
the finish. `Merged` is the merge done; every
other is why it was not, and what landed before it stays in the
Store.

A payload leads with one byte saying which, and the rest is that
variant's own JSON; a bare answer carries nothing after its tag.

# Unauthorized

`Unauthorized`, tag `3`,
`UnauthorizedWithMessage`, tag `14`
and then the message, and
`UnauthorizedWithError`, tag `13`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload, and a bare variant the string alone.
The wire is the tag byte and the payload, never this."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BLOB = 0
ADDED = 1
MERGED = 2
UNAUTHORIZED = 3
UNAUTHORIZED_WITH_ERROR = 13
UNAUTHORIZED_WITH_MESSAGE = 14
NOT_FOUND = 4
UNSUPPORTED = 5
UNAVAILABLE = 6
PLATFORM_REPEATED = 7
PLATFORM_NOT_FOUND = 8
INSUFFICIENT_CAPACITY = 9
PROOF_FAILED = 10
MALFORMED = 11
ERROR = 12


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, BlobVariant):
        return tagged(BLOB, json(frame.blob))
    if isinstance(frame, AddedVariant):
        return tagged(ADDED, json(frame.added))
    if isinstance(frame, MergedVariant):
        return tagged(MERGED, json(frame.merged))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    if frame == "unauthorized":
        return tagged(UNAUTHORIZED)
    if frame == "not_found":
        return tagged(NOT_FOUND)
    if frame == "unsupported":
        return tagged(UNSUPPORTED)
    if frame == "unavailable":
        return tagged(UNAVAILABLE)
    if frame == "platform_repeated":
        return tagged(PLATFORM_REPEATED)
    if frame == "platform_not_found":
        return tagged(PLATFORM_NOT_FOUND)
    if frame == "insufficient_capacity":
        return tagged(INSUFFICIENT_CAPACITY)
    if frame == "proof_failed":
        return tagged(PROOF_FAILED)
    return tagged(MALFORMED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == BLOB:
        return BlobVariant(blob=parse(Blob, rest))
    if tag == ADDED:
        return AddedVariant(added=parse(Added, rest))
    if tag == MERGED:
        return MergedVariant(merged=parse(Merged, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNSUPPORTED:
        return "unsupported"
    if tag == UNAVAILABLE:
        return "unavailable"
    if tag == PLATFORM_REPEATED:
        return "platform_repeated"
    if tag == PLATFORM_NOT_FOUND:
        return "platform_not_found"
    if tag == INSUFFICIENT_CAPACITY:
        return "insufficient_capacity"
    if tag == PROOF_FAILED:
        return "proof_failed"
    if tag == MALFORMED:
        return "malformed"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
