"""What an info channel answers."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from ..document import DOCUMENT, Document

__all__ = ["Frame", "FRAME", "InfoVariant", "ErrorVariant", "encode", "decode"]


class InfoVariant(Strict):
    """The image's `/.diverge/DIVERGE.md`, parsed: see `Document`. Tag
    `0`. Its `schema` is the JSON Schema of the arguments the image's
    program accepts, as the image states it; its `body` is the prose
    beneath."""

    info: Document


class ErrorVariant(Strict):
    """A failure. Tag `2`. The file is there and could not be read, or
    is there and is not a document (it breaks a rule of `parse`) or the
    container could not be asked. See `shared.error.Error` for why it
    says so little."""

    error: shared_error.Error


Frame = InfoVariant | Literal["missing"] | ErrorVariant | Literal["too_large"]
"""The image's document, that it has none, why it could not be read, or
that it is too large to be. One frame is all there is: this is not a
stream, and a channel carrying one of these finishes immediately after.

```text
[0][document JSON ...]   the image's /.diverge/DIVERGE.md, parsed
[1]                      the image ships no /.diverge/DIVERGE.md
[2][error JSON ...]      the file could not be read, or is not a document, and why
[3]                      the file is larger than 1048576 bytes
```

`missing` is not a failure but a fact about the image: the file was
looked for at its path and was not there. `too_large`: the provider
measured the file as the image holds it and read none of it."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

INFO = 0
MISSING = 1
ERROR = 2
TOO_LARGE = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON, if it has any."""
    if isinstance(frame, InfoVariant):
        return tagged(INFO, json(frame.info, DOCUMENT))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(MISSING if frame == "missing" else TOO_LARGE)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own JSON,
    parsed as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == INFO:
        return InfoVariant(info=value_of(DOCUMENT, rest))
    if tag == MISSING:
        return "missing"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)


