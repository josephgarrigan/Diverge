"""What goes into a terminal."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.cancel import Cancels, scope
from diverge_sdk.wire.decode import DecodeError, content, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from .open import Open

__all__ = ["Input", "INPUT", "Stdin", "Resize", "InputError", "CANCELS", "STDIN", "RESIZE", "CANCEL", "encode", "decode"]

STDIN = 0
"""Tag of `Stdin`."""
RESIZE = 1
"""Tag of `Resize`."""
CANCEL = 2
"""Tag of `"cancel"`."""

CANCELS: Cancels = scope(CANCEL)
"""What a request with this input says of cancels: `"cancel"` ends its
scope, and none of its channels is cancelled apart from it."""


class Stdin(Strict):
    """Tag `0`: bytes written to the terminal, in the order sent."""

    stdin: Base64


class Resize(Strict):
    """Tag `1`: the terminal's new size."""

    resize: Open


Input = Stdin | Resize | Literal["cancel"]
"""One thing a caller puts into a terminal: one byte of tag, then the
bytes as they are for `Stdin`, JSON for `Resize`, nothing for
`"cancel"` (tag `2`: kill the shell)."""

INPUT: TypeAdapter[Stdin | Resize | Literal["cancel"]] = TypeAdapter(Input)

InputError = DecodeError
"""Input that did not decode: no tag, a tag no variant is, or a size
whose JSON did not parse. The shared `DecodeError`."""


def encode(input_: Stdin | Resize | Literal["cancel"]) -> bytes:
    """The input's payload: its tag, then the bytes or the JSON."""
    if isinstance(input_, Stdin):
        return tagged(STDIN, input_.stdin)
    if isinstance(input_, Resize):
        return tagged(RESIZE, json(input_.resize))
    return tagged(CANCEL)


def decode(data: bytes) -> Stdin | Resize | Literal["cancel"]:
    """The input out of its payload."""
    tag, rest = split_tag(data)
    if tag == STDIN:
        return Stdin(stdin=content(rest))
    if tag == RESIZE:
        return Resize(resize=value_of(Open, rest))
    if tag == CANCEL:
        return "cancel"
    raise DecodeError("unexpected_tag", tag)
