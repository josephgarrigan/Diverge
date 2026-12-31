"""One piece of one file, and which file."""

from __future__ import annotations

import json as _json
from dataclasses import dataclass
from typing import Annotated, Any, Literal

from pydantic import Field, TypeAdapter, ValidationError

from diverge_sdk._model import Model
from diverge_sdk.wire.encode import json

__all__ = ["Chunk", "ChunkJson", "ChunkError", "ChunkErrorKind", "answer_schema", "encode", "decode"]

_PATH: TypeAdapter[list[str]] = TypeAdapter(list[str])


@dataclass(frozen=True)
class Chunk:
    """One piece of one file in a download, with the file's path.

    # The path is relative to what was asked for

    A download names a file or a directory. The chunks of a file carry
    the empty path, `[]`. The chunks of a file in a directory carry its
    path within that directory, as components, so a directory `src`
    holding `a/b.txt` sends chunks with the path `["a","b.txt"]`. Every
    chunk carries its path, the file's chunks are consecutive and in
    order. Files come in bytewise order of their paths. A zero-byte file
    is exactly one chunk with an empty body. A directory with no file in
    it is not sent: a download is files.

    # On the wire

    A `u32`, big-endian, then that many bytes of JSON (the path as an
    array of strings), then the body, at most `CHUNK_SIZE`, raw to the
    end of the payload. As JSON (`json_form`), the path and the body's
    size as `bytes`: see `ChunkJson`."""

    path: list[str]
    """The file, relative to what was asked for: empty for the file
    itself, its path within the directory otherwise. Each component a
    name: not empty, not `.` or `..`, holding no `/` and no NUL."""
    body: bytes
    """The piece, appended to the pieces of the same file before it.
    Empty for a zero-byte file's one chunk."""

    def json_form(self) -> ChunkJson:
        """As JSON, for a client that prints what the civilization answered:
        the path, and the body's size as `bytes`. The Rust's
        `Serialize`."""
        return ChunkJson(path=list(self.path), bytes=len(self.body))


class ChunkJson(Model):
    """A chunk as JSON writes it: the path, and how many bytes, never
    the bytes."""

    path: list[str]
    """The file's path, as components."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many bytes the piece carried."""


ChunkErrorKind = Literal["short", "path"]
"""Why a chunk could not be read: fewer bytes than the length prefix or
the path it counts (`short`), or a path that did not parse as a JSON
array of strings (`path`)."""


class ChunkError(Exception):
    """A chunk that could not be read; the parser's error, for `path`,
    is its cause."""

    kind: ChunkErrorKind

    def __init__(self, kind: ChunkErrorKind) -> None:
        super().__init__("download chunk is shorter than its path" if kind == "short" else "download chunk path did not parse")
        self.kind = kind


def answer_schema() -> dict[str, Any]:
    """The JSON Schema of a download's answer as JSON writes it, the
    shape the download response frames and items share: `"not_found"`,
    `"unauthorized"`, `{"unauthorized_with_error":...}`,
    `{"unauthorized_with_message":...}`, `{"error":...}`, or `{"chunk":{"path":...,"bytes":...}}`."""
    any_of: list[dict[str, Any]] = [
        {"type": "string", "const": "not_found"},
        {"type": "string", "const": "unauthorized"},
    ]
    any_of.append(
        {"type": "object", "properties": {"unauthorized_with_error": {}}, "required": ["unauthorized_with_error"], "additionalProperties": False}
    )
    any_of.append(
        {"type": "object", "properties": {"unauthorized_with_message": {"type": "string"}}, "required": ["unauthorized_with_message"], "additionalProperties": False}
    )
    any_of.append({"type": "object", "properties": {"error": {}}, "required": ["error"], "additionalProperties": False})
    any_of.append(
        {"type": "object", "properties": {"chunk": ChunkJson.model_json_schema()}, "required": ["chunk"], "additionalProperties": False}
    )
    return {"anyOf": any_of}


def encode(chunk: Chunk) -> bytes:
    """The path's length as a big-endian `u32`, the path's JSON, then
    the body."""
    path = json(chunk.path)
    return len(path).to_bytes(4, "big") + path + chunk.body


def decode(data: bytes) -> Chunk:
    """A chunk out of its payload: two ways to fail, and only one of them
    is JSON."""
    if len(data) < 4:
        raise ChunkError("short")
    length = int.from_bytes(data[:4], "big")
    if len(data) < 4 + length:
        raise ChunkError("short")
    try:
        path = _PATH.validate_json(data[4 : 4 + length])
    except (ValidationError, ValueError, _json.JSONDecodeError) as cause:
        raise ChunkError("path") from cause
    return Chunk(path=path, body=bytes(data[4 + length :]))
