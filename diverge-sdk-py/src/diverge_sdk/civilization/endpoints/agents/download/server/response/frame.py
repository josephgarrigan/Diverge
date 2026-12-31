"""What a server's response frame carries for a download."""

from __future__ import annotations

from typing import Any, Literal

from pydantic import TypeAdapter, field_serializer

from diverge_sdk._model import Strict
from diverge_sdk.civilization import download
from diverge_sdk.civilization.download import Chunk
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "ChunkVariant", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "CHUNK", "NOT_FOUND", "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE", "ERROR", "encode", "decode"]


class ChunkVariant(Strict):
    """One piece of one file, with its path. Tag `0`. As JSON, the chunk
    by its path and its size, never its bytes:
    `{"chunk":{"path":[...],"bytes":12}}`."""

    chunk: Chunk
    """The piece and the file it is of: see `civilization.download.Chunk`."""

    @field_serializer("chunk")
    def _chunk_json(self, chunk: Chunk) -> dict[str, Any]:
        return chunk.json_form().model_dump(mode="json")


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = ChunkVariant | Literal["not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A download's answer: one chunk, nothing is the one named, unauthorized,
or a failure.

A download is a stream: zero or more chunks, each one piece of one file
with the file's path - see `Chunk` for the order and what a path is
relative to - then the finish; or exactly one
`NotFound`, then the finish; or exactly one
`Unauthorized`, then the finish; or chunks and
then exactly one error, then the finish. A payload leads with one byte
saying which - `0` for `Chunk`, `1` for
`NotFound`, `2` for
`Unauthorized`, `4` for
`UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for
`Error` - and the rest is that variant's own bytes: the
chunk as `Chunk` lays it out, nothing for the next two, the error's
JSON for the last.

# A finish with nothing is an answer

A directory with no file in it: a scope that finishes with no
response before it is that answer, not a failure. A zero-byte file
is one chunk, never nothing. `NotFound` is an
ANSWER: no agent is the one named, or nothing is at the path, and
nothing was sent. An `Error` is a failure: the civilization
could not read, or could not go on reading, in its own words. Chunks
sent before the failure precede the error; none follow it, and what
was sent is not whole.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

See the `Serialize` below: the variant, snake case, over its
payload, a chunk by its path and its size."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CHUNK = 0
NOT_FOUND = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own bytes, if it has any."""
    if isinstance(frame, ChunkVariant):
        return tagged(CHUNK, download.encode(frame.chunk))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own bytes,
    read as what the tag promised. A chunk that will not read is the
    `body` error, the `ChunkError` its cause."""
    tag, rest = split_tag(data)
    if tag == CHUNK:
        try:
            return ChunkVariant(chunk=download.decode(rest))
        except download.ChunkError as cause:
            raise DecodeError("body") from cause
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
    raise DecodeError("unexpected_tag", tag)
