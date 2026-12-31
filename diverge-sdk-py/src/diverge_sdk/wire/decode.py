"""How a payload's bytes come back out as a type.

Deliberately narrower than "parse": a decoder says which format a
payload is in, and says it once, beside the type, so a payload has
exactly one wire form. The bytes handed to a decoder are the payload
alone; the frame header has already been split off.
"""

from __future__ import annotations

import inspect
import json as _json
from collections.abc import Callable
from typing import Any, Literal, TypeAlias, TypeVar

from pydantic import BaseModel, TypeAdapter, ValidationError

from diverge_sdk import CHUNK_SIZE, MAX_VALUE_SIZE

__all__ = [
    "Decode",
    "DecodeError",
    "DecodeErrorKind",
    "split_tag",
    "text",
    "json_of",
    "parse",
    "content",
    "over",
    "value",
    "value_of",
]

DecodeErrorKind = Literal["empty", "unexpected_tag", "body", "too_large"]
"""Why a tagged payload could not be read."""

T = TypeVar("T")

Decode: TypeAlias = Callable[[bytes], T]
"""A decoder: the payload bytes to the value they carry, raising
`DecodeError` (or the payload's own error) for bytes that are not
it. The Rust's `Decode` trait, as the function beside each type that
implements it."""


class DecodeError(Exception):
    """A payload with no tag byte at all, a tag that names no variant
    of the type being read, a body that would not parse as what the
    tag promised, or a payload over the limit of what it is
    (`too_large`), which is not read at all. The one decode failure every
    frame raises: the parser's own error is its `__cause__`."""

    kind: DecodeErrorKind
    """Which."""
    tag: int | None
    """The tag read, for `unexpected_tag`."""

    def __init__(self, kind: DecodeErrorKind, tag: int | None = None) -> None:
        super().__init__(
            "the payload is empty"
            if kind == "empty"
            else f"the tag {tag} names no variant"
            if kind == "unexpected_tag"
            else "the payload is over the limit of what it is"
            if kind == "too_large"
            else "the body would not parse"
        )
        self.kind = kind
        self.tag = tag


def split_tag(data: bytes) -> tuple[int, bytes]:
    """The tag byte and the rest; an empty payload is the `empty` error."""
    if not data:
        raise DecodeError("empty")
    return data[0], data[1:]


def text(data: bytes) -> str:
    """`data` as UTF-8 text; bytes that are not are the `body` error."""
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError as cause:
        raise DecodeError("body") from cause


def json_of(data: bytes) -> Any:
    """`data` as one JSON value; anything else is the `body` error."""
    try:
        return _json.loads(text(data))
    except ValueError as cause:
        raise DecodeError("body") from cause


def parse(kind: type[T] | TypeAdapter[T], data: bytes) -> T:
    """`data` as one JSON value of `kind`, a model or an adapter,
    validated; anything else is the `body` error, with pydantic's own
    error, which names the member that failed, as its cause."""
    try:
        if isinstance(kind, TypeAdapter):
            return kind.validate_json(data)
        if inspect.isclass(kind) and issubclass(kind, BaseModel):
            return kind.model_validate_json(data)  # type: ignore[return-value]
        return TypeAdapter(kind).validate_json(data)
    except (ValidationError, ValueError) as cause:
        raise DecodeError("body") from cause


def content(data: bytes) -> bytes:
    """The bytes of a frame that carries content, `data` the whole of
    them: refused over `CHUNK_SIZE`, the `too_large` error. Every
    `decode` of content reads it with this, and so nobody reads more of
    it than a frame may carry."""
    if len(data) > CHUNK_SIZE:
        raise DecodeError("too_large")
    return data


def over(data: bytes) -> bool:
    """Whether `data`, the whole of a value, is over `MAX_VALUE_SIZE`.
    What the `decode` of a frame that has a `"too_large"` asks first: a
    value over it is read as the `"too_large"` that should have been
    sent, so whoever reads the frame handles the two as one."""
    return len(data) > MAX_VALUE_SIZE


def value(data: bytes) -> bytes:
    """`data`, the whole of a value: refused over `MAX_VALUE_SIZE`, the
    `too_large` error."""
    if over(data):
        raise DecodeError("too_large")
    return data


def value_of(kind: type[T] | TypeAdapter[T], data: bytes) -> T:
    """The JSON value of `kind` that `data` is the whole of, refused as
    `value` does. Every `decode` of the provider's protocol and the
    container proxy's reads JSON with this. The civilization's answers are
    read with `parse`: a log's entry may hold two values."""
    return parse(kind, value(data))
