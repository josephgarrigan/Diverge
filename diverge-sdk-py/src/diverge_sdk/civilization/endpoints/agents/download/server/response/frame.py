"""What a server's response frame carries for a download."""

from __future__ import annotations

from typing import Any, Literal

from pydantic import TypeAdapter, field_serializer

from diverge_sdk._model import Strict
from diverge_sdk.civilization import download
from diverge_sdk.civilization.download import Chunk
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "ChunkVariant", "ErrorVariant", "CHUNK", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class ChunkVariant(Strict):
    """One piece of one file, with its path. Tag `0`. As JSON, the chunk
    by its path and its size, never its bytes:
    `{"chunk":{"path":[...],"bytes":12}}`."""

    chunk: Chunk
    """The piece and the file it is of: see `civilization.download.Chunk`."""

    @field_serializer("chunk")
    def _chunk_json(self, chunk: Chunk) -> dict[str, Any]:
        return chunk.json_form().model_dump(mode="json")


class ErrorVariant(Strict):
    """A failure. Tag `3`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = ChunkVariant | Literal["not_found", "forbidden"] | ErrorVariant
"""A download's answer: one chunk, nothing is the one named, forbidden,
or a failure.

A download is a stream: zero or more chunks, each one piece of one file
with the file's path (see `civilization.download.Chunk` for the order and what
a path is relative to), then the finish; or exactly one `not_found`,
then the finish; or exactly one `forbidden`, then the finish; or chunks
and then exactly one error, then the finish. A payload leads with one
byte saying which (`0` chunk, `1` not_found, `2` forbidden, `3` error)
and the rest is that variant's own bytes: the chunk as
`civilization.download` lays it out, nothing for the next two, the error's
JSON for the last.

A directory with no file in it is a scope that finishes with no response
before it: that answer, not a failure. A zero-byte file is one chunk,
never nothing. `not_found` is an ANSWER: no agent is the one named, or nothing
is at the path, and nothing was sent. An `error` is a failure: the
civilization could not read, or could not go on reading; chunks sent before it
precede it, none follow it, and what was sent is not whole.

`forbidden` is an answer every endpoint has: the account the request is
served for (the connection's), or the tool the request came from, holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`civilization.grant`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CHUNK = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own bytes, if it has any."""
    if isinstance(frame, ChunkVariant):
        return tagged(CHUNK, download.encode(frame.chunk))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else FORBIDDEN)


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
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
