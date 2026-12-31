"""What a server's response frame carries for an image publish."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.images.push.server.response.added import Added
from diverge_sdk.civilization.endpoints.images.push.server.response.blob import Blob
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

from .merged import Merged
from .published import Published
from .uploaded import Uploaded

__all__ = ["Frame", "FRAME", "BlobVariant", "AddedVariant", "MergedVariant", "UploadedVariant", "PublishedVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "encode", "decode"]


class BlobVariant(Strict):
    """A blob pulled onto the provider and verified. Tag `0`."""

    blob: Blob


class AddedVariant(Strict):
    """Some of the platforms taken are now held on the provider. Tag `1`."""

    added: Added


class MergedVariant(Strict):
    """The parts are one image in the civilization's Store on the provider. Tag
    `2`."""

    merged: Merged


class UploadedVariant(Strict):
    """A blob the registry took. Tag `3`."""

    uploaded: Uploaded


class PublishedVariant(Strict):
    """The registry holds the image. Tag `4`."""

    published: Published


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `19`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `20`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure, in the civilization's words or the provider's. Tag `18`."""

    error: shared_error.Error


Frame = BlobVariant | AddedVariant | MergedVariant | UploadedVariant | PublishedVariant | Literal["unauthorized"] | Literal["not_found"] | Literal["no_provider"] | Literal["registry_unlisted"] | Literal["unsupported"] | Literal["unavailable"] | Literal["platform_repeated"] | Literal["platform_not_found"] | Literal["insufficient_capacity"] | Literal["proof_failed"] | Literal["malformed"] | Literal["registry_unauthorized"] | Literal["denied"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""What happened, as it happened, or the one answer that ends the
publish.

A publish is a stream with an end. The rules:

1. **What happened, in the order it happened**: zero or more
   `Blob`, one per blob pulled onto the provider;
   zero or more `Added`, one per group of platforms
   that landed there; at most one `Merged`, where
   the parts were made one image; zero or more
   `Uploaded`, one per blob the registry took.
2. **Then exactly one of the others**, and the finish, and nothing
   after it. `Published` is the one that ends
   it well.
3. **Judged first.** `Unauthorized`, `NotFound`, `NoProvider`,
   `RegistryUnlisted`, `Unsupported` and `PlatformRepeated` come
   with nothing before them: nothing was asked of any provider.
4. **What was told stays true.** An answer that ends the publish
   badly takes back nothing a `Blob`, an `Added` or a `Merged`
   before it said: what was brought in is in the civilization's Store on
   the provider still.

A payload leads with one byte saying which, and the rest is that
variant's own JSON; a bare answer carries nothing after its tag.

# Unauthorized

`Unauthorized`, tag `5`,
`UnauthorizedWithMessage`, tag `20`
and then the message, and
`UnauthorizedWithError`, tag `19`
and then the error, are answers every endpoint has: the authorizer
of whoever the request is served for refused it, saying more or not,
or gave no answer,
and nothing was done. Each comes alone, with nothing before it,
then the finish. Nothing is retried. See
`authorizer`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

BLOB = 0
ADDED = 1
MERGED = 2
UPLOADED = 3
PUBLISHED = 4
UNAUTHORIZED = 5
UNAUTHORIZED_WITH_ERROR = 19
UNAUTHORIZED_WITH_MESSAGE = 20
NOT_FOUND = 6
NO_PROVIDER = 7
REGISTRY_UNLISTED = 8
UNSUPPORTED = 9
UNAVAILABLE = 10
PLATFORM_REPEATED = 11
PLATFORM_NOT_FOUND = 12
INSUFFICIENT_CAPACITY = 13
PROOF_FAILED = 14
MALFORMED = 15
REGISTRY_UNAUTHORIZED = 16
DENIED = 17
ERROR = 18


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, BlobVariant):
        return tagged(BLOB, json(frame.blob))
    if isinstance(frame, AddedVariant):
        return tagged(ADDED, json(frame.added))
    if isinstance(frame, MergedVariant):
        return tagged(MERGED, json(frame.merged))
    if isinstance(frame, UploadedVariant):
        return tagged(UPLOADED, json(frame.uploaded))
    if isinstance(frame, PublishedVariant):
        return tagged(PUBLISHED, json(frame.published))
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
    if frame == "no_provider":
        return tagged(NO_PROVIDER)
    if frame == "registry_unlisted":
        return tagged(REGISTRY_UNLISTED)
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
    if frame == "malformed":
        return tagged(MALFORMED)
    if frame == "registry_unauthorized":
        return tagged(REGISTRY_UNAUTHORIZED)
    return tagged(DENIED)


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
    if tag == UPLOADED:
        return UploadedVariant(uploaded=parse(Uploaded, rest))
    if tag == PUBLISHED:
        return PublishedVariant(published=parse(Published, rest))
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == NO_PROVIDER:
        return "no_provider"
    if tag == REGISTRY_UNLISTED:
        return "registry_unlisted"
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
    if tag == REGISTRY_UNAUTHORIZED:
        return "registry_unauthorized"
    if tag == DENIED:
        return "denied"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
