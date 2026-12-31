"""What an icon channel answers."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.info.limit import MAX_BYTES
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "IconVariant", "ErrorVariant", "encode", "decode"]


class IconVariant(Strict):
    """The icon. Tag `0`. Everything after the tag is the file, byte for
    byte as the image holds it: no length before it, no encoding over
    it, and nothing after it. It is at most `1048576` bytes, and a valid
    image of the kind and the size its name says, which the provider
    has checked."""

    icon: bytes


class ErrorVariant(Strict):
    """A failure. Tag `2`. The file is there and is not the icon its
    name says (the error's `kind` is `icon`) or the image could not be
    read. See `shared.error.Error` for why it says so little."""

    error: shared_error.Error


Frame = IconVariant | Literal["missing"] | ErrorVariant | Literal["too_large"]
"""One of an image's icons, that the image ships none, why it could not
be read, or that it is too large to be. One frame is all there is.

```text
[0][the file's bytes ...]   the icon: every byte of the file, and no other
[1]                         the image ships no such icon
[2][error JSON ...]         the file is not a valid icon, or could not be read, and why
[3]                         the file is larger than 1048576 bytes
```

The provider reads the icon's file, `/.diverge/` followed by its fixed
name (`Which.file`), out of the image, and no other file. In order:
no such regular file is `missing`; larger than `MAX_BYTES` is
`too_large`; not the icon its name says, as `Which.validate` judges
it, is the error, of kind `icon`; otherwise the icon. In-memory only:
this frame has no JSON form."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

ICON = 0
MISSING = 1
ERROR = 2
TOO_LARGE = 3


def encode(frame: Frame) -> bytes:
    """A tag, then the icon's bytes or the error's JSON, if either."""
    if isinstance(frame, IconVariant):
        return tagged(ICON, frame.icon)
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(MISSING if frame == "missing" else TOO_LARGE)


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if tag == ICON:
        # One sent over the limit is read as the one that says so.
        return "too_large" if len(rest) > MAX_BYTES else IconVariant(icon=rest)
    if tag == MISSING:
        return "missing"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
