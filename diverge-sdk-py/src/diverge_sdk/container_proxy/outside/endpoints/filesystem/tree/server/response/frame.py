"""What a server's response frame carries for a tree."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.filetree.response import frame as filetree
from diverge_sdk.wire.decode import DecodeError, over, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Filetree", "ErrorVariant", "encode", "decode"]


class Filetree(Strict):
    """One change on the container's filesystem. Tag `0`. A
    `shared.filetree` stream over the container's own root (one snapshot,
    then one frame per change) which is the same thing the provider
    answers the caller with on its own filetree channel, one hop on."""

    filetree: filetree.Frame


class ErrorVariant(Strict):
    """A failure. Tag `1`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Filetree | ErrorVariant | Literal["too_large"]
"""One change on the container's filesystem, or the news that the tree
cannot be watched. A payload leads with one byte saying which (`0`
`Filetree`, `1` `ErrorVariant`) and the rest is that variant's own
bytes: a filetree frame is postcard's and is handed to postcard; an
error is JSON, because a JSON value cannot come back out of postcard at
all.

| the scope ends with | means |
|---------------------|-------|
| frames, then a finish | the watch ended: the client cancelled, or the proxy is ending |
| an error, then a finish | the tree could not be watched, or is no longer |

A snapshot comes first and may come again: see `shared.filetree` for
when. What is an error is only the watch failing to exist: a watcher not
made, a root that cannot be watched, a walk that died. Everything short
of that (a corner the proxy could not watch) is reported in the tree.

Not an alias of the filetree frame: a watch can also fail and a
filetree cannot. What a change to a tree looks like is shared, and what
can go wrong watching one belongs to this scope.

`"too_large"` (tag `2`, nothing after it): the tree, or one change to it, is
over `MAX_VALUE_SIZE`, and is not sent. The finish follows. One sent over
the limit all the same is read as this.
"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_FILETREE = 0
_ERROR = 1
_TOO_LARGE = 2


def encode(frame: Frame) -> bytes:
    """The tag, then the filetree frame's postcard or the error's JSON."""
    if frame == "too_large":
        return tagged(_TOO_LARGE)
    if isinstance(frame, Filetree):
        return tagged(_FILETREE, filetree.encode(frame.filetree))
    return tagged(_ERROR, shared_error.encode(frame.error))


def decode(data: bytes) -> Frame:
    """A frame out of its payload."""
    tag, rest = split_tag(data)
    if over(rest):
        return "too_large"
    if tag == _FILETREE:
        return Filetree(filetree=filetree.decode(rest))
    if tag == _ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    if tag == _TOO_LARGE:
        return "too_large"
    raise DecodeError("unexpected_tag", tag)
