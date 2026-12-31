"""What goes into a frontend request after its head."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.base64 import Base64
from diverge_sdk.wire.cancel import Cancels, scope
from diverge_sdk.wire.decode import DecodeError, content, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Input", "INPUT", "Body", "InputError", "CANCELS", "BODY", "END", "CANCEL", "encode", "decode"]

BODY = 0
"""Tag of `Body`."""
END = 1
"""Tag of `"end"`."""
CANCEL = 2
"""Tag of `"cancel"`."""

CANCELS: Cancels = scope(CANCEL)
"""What a request with this input says of cancels: `"cancel"` ends its
scope, and none of its channels is cancelled apart from it."""


class Body(Strict):
    """Tag `0`: a piece of the request's body, or, after a `101`, of what
    the page sends."""

    body: Base64


Input = Body | Literal["end", "cancel"]
"""One thing a caller puts into a frontend request: one byte of tag,
then the bytes as they are for `Body`, nothing for the rest. `"end"`,
tag `1`: the body is done. `"cancel"`, tag `2`: drop the request."""

INPUT: TypeAdapter[Body | Literal["end", "cancel"]] = TypeAdapter(Input)

InputError = DecodeError
"""Input that did not decode: no tag at all, or a tag no variant is. The
shared `DecodeError`."""


def encode(input_: Body | Literal["end", "cancel"]) -> bytes:
    """The input's payload: its tag, then the bytes for a `Body`."""
    if isinstance(input_, Body):
        return tagged(BODY, input_.body)
    return tagged(END if input_ == "end" else CANCEL)


def decode(data: bytes) -> Body | Literal["end", "cancel"]:
    """The input out of its payload."""
    tag, rest = split_tag(data)
    if tag == BODY:
        return Body(body=content(rest))
    if tag == END:
        return "end"
    if tag == CANCEL:
        return "cancel"
    raise DecodeError("unexpected_tag", tag)
