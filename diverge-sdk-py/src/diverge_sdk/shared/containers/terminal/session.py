"""A terminal held by the provider: opened, attached, written to,
resized and closed by its id, on the run scope's channels.

The rules:

1. `open` starts a terminal and answers its id, which names it on every
   channel after; it lives until `close`, until its shell exits, or
   until the run ends: nothing else ends it.
2. `attach` streams its output: what it said while nobody was attached
   (its scrollback, the last `SCROLLBACK` bytes) first, then what it
   says, then how its shell ended. Dropping the attach only detaches; a
   second attach takes the place of the first.
3. `stdin` writes bytes to it and `resize` sets its size, each answered
   by one `Answer` once done. A caller sends its next `stdin` once the
   last is answered, which is what keeps them in order.
4. An id that names no open terminal is answered with an error.
"""

from __future__ import annotations

import struct
from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, content, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "SCROLLBACK",
    "Id",
    "Resize",
    "Stdin",
    "Short",
    "Opened",
    "OPENED_ADAPTER",
    "OpenedVariant",
    "Answer",
    "ANSWER",
    "ErrorVariant",
    "AnswerError",
    "OPENED",
    "DONE",
    "ERROR",
    "encode_stdin",
    "decode_stdin",
    "encode_opened",
    "decode_opened",
    "encode_answer",
    "decode_answer",
]

SCROLLBACK = 1024 * 1024
"""How many bytes of output a terminal keeps while nobody is attached:
the oldest go first."""

U32 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]
U16 = Annotated[int, Field(ge=0, le=0xFFFF)]


class Id(Model):
    """A terminal, by its id."""

    id: U32
    """The id `open` answered."""


class Resize(Model):
    """A terminal's new size, by its id."""

    id: U32
    """The id `open` answered."""
    cols: U16
    """Characters across a line."""
    rows: U16
    """Lines down the screen."""


class Stdin(Model):
    """Bytes for a terminal's stdin: its id as a `u32` big-endian, then
    the bytes as they are."""

    id: U32
    """The id `open` answered."""
    bytes: bytes
    """What is written, verbatim."""


class Short(DecodeError):
    """A stdin with no id in front: fewer than four bytes."""

    def __init__(self) -> None:
        super().__init__("body")
        self.args = ("terminal stdin holds no id",)


AnswerError = DecodeError
"""An answer that did not decode: no tag or no id after it, a tag no
variant is, or an error whose JSON did not parse. The shared
`DecodeError`."""

OPENED = 0
"""Tag of `OpenedVariant`."""
DONE = 0
"""Tag of `"done"`."""
ERROR = 1
"""Tag of `ErrorVariant`, in both answers."""


class OpenedVariant(Strict):
    """The terminal runs, by this id."""

    opened: U32


class ErrorVariant(Strict):
    """Not done, and why: an id that names no open terminal among the
    reasons."""

    error: shared_error.Error


Opened = OpenedVariant | ErrorVariant
"""What `open` is answered with: tag `0` and the id as a `u32`
big-endian, or tag `1` and the error's JSON."""

OPENED_ADAPTER: TypeAdapter[OpenedVariant | ErrorVariant] = TypeAdapter(Opened)

Answer = Literal["done"] | ErrorVariant
"""What `stdin`, `resize` and `close` are answered with: tag `0`, done,
or tag `1` and the error's JSON."""

ANSWER: TypeAdapter[Literal["done"] | ErrorVariant] = TypeAdapter(Answer)


def encode_stdin(stdin: Stdin) -> bytes:
    """The id, big-endian, then the bytes."""
    return struct.pack(">I", stdin.id) + stdin.bytes


def decode_stdin(data: bytes) -> Stdin:
    """A stdin out of its bytes; fewer than four is `Short`."""
    if len(data) < 4:
        raise Short()
    return Stdin(id=struct.unpack(">I", data[:4])[0], bytes=content(data[4:]))


def encode_opened(opened: OpenedVariant | ErrorVariant) -> bytes:
    """Tag `0` and the id, or tag `1` and the error's JSON."""
    if isinstance(opened, OpenedVariant):
        return tagged(OPENED, struct.pack(">I", opened.opened))
    return tagged(ERROR, shared_error.encode(opened.error))


def decode_opened(data: bytes) -> OpenedVariant | ErrorVariant:
    """An `Opened` out of its payload. Four bytes of id are read after
    tag `0` and anything after them is ignored, as the Rust does."""
    tag, rest = split_tag(data)
    if tag == OPENED:
        if len(rest) < 4:
            raise DecodeError("empty")
        return OpenedVariant(opened=struct.unpack(">I", rest[:4])[0])
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)


def encode_answer(answer: Literal["done"] | ErrorVariant) -> bytes:
    """Tag `0`, or tag `1` and the error's JSON."""
    if isinstance(answer, ErrorVariant):
        return tagged(ERROR, shared_error.encode(answer.error))
    return tagged(DONE)


def decode_answer(data: bytes) -> Literal["done"] | ErrorVariant:
    """An `Answer` out of its payload."""
    tag, rest = split_tag(data)
    if tag == DONE:
        return "done"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
