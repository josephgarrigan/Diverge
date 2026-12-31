"""The answer, or why there is none."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.decode import DecodeError, over, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .answer import Answer

__all__ = ["Frame", "FRAME", "AnswerVariant", "ErrorVariant", "encode", "decode"]


class AnswerVariant(Strict):
    """What the program said. Tag `0`."""

    answer: Answer


class ErrorVariant(Strict):
    """It said nothing that can be read as an answer, and this is why. Tag
    `1`."""

    error: shared_error.Error


Frame = AnswerVariant | ErrorVariant | Literal["too_large"]
"""The program's answer, or why it gave none. A payload leads with one
byte saying which, and the rest is that variant's own JSON.

`"too_large"` (tag `2`, nothing after it): what the program said is over
`MAX_VALUE_SIZE`, and is not sent. There is no answer. One sent over the
limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

ANSWER = 0
ERROR = 1
TOO_LARGE = 2
"""Tag for `"too_large"`."""


def encode(frame: Frame) -> bytes:
    """A tag, then the variant's own JSON."""
    if frame == "too_large":
        return tagged(TOO_LARGE)
    if isinstance(frame, AnswerVariant):
        return tagged(ANSWER, json(frame.answer))
    return tagged(ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == ANSWER:
        return AnswerVariant(answer=value_of(Answer, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
