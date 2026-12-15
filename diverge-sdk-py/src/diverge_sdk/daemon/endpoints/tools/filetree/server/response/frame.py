"""What a server's response frame carries for a filetree."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.filetree import response as tree
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Filetree", "ErrorVariant", "FILETREE", "NOT_FOUND", "FORBIDDEN", "ERROR", "encode", "decode"]


class Filetree(Strict):
    """One change on the container's tree: the snapshot first, then one
    per change. Tag `0`. As JSON, the tree's frame tagged, as
    `shared.filetree.response.json` writes it:
    `{"filetree":{"type":"snapshot",...}}`."""

    filetree: tree.Frame


class ErrorVariant(Strict):
    """A failure. Tag `3`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Filetree | Literal["not_found", "forbidden"] | ErrorVariant
"""A filetree's answer: one change on the container's tree,
no tool is the one named, forbidden, or a failure.

A filetree is a stream: a snapshot of the whole container, then one
frame per change, for as long as the scope lives (until the client cancels or the tool's run ends),
and then the finish; or exactly one `not_found`, then the finish; or
exactly one `forbidden`, then the finish; or frames and then exactly one
error, then the finish. A payload leads with one byte saying which (`0`
filetree, `1` not_found, `2` forbidden, `3` error) and the rest is that
variant's own bytes: a `shared.filetree` frame in postcard for the
first, as the provider protocol carries one, nothing for the next two,
the error's JSON for the last.

The tree is the container's root with every mount in it: the provider's
own tree of the container, which leaves the FUSE mounts out, with each
FUSE mount's subtree spliced in at its mount point by the daemon. A
change under a FUSE mount is reported as any other change is, and every
directory under one has `changes` `True`. Every path is from the
container's root.

`not_found` is an ANSWER: no tool is the one named, and nothing was sent. An
`error` is a failure: the daemon could not watch the container, or could
no longer. Frames sent before the failure precede the error; none follow
it.

`forbidden` is an answer every endpoint has: the account the request is
served for (the connection's), or the tool the request came from, holds
no grant allowing what the request asks over what it names, and nothing
changed. Where the answer is a stream it comes as an error does: exactly
one, with nothing before it, then the finish. Nothing is retried. See
`daemon.grant`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

FILETREE = 0
NOT_FOUND = 1
FORBIDDEN = 2
ERROR = 3


def encode(frame: Frame) -> bytes:
    """Two formats, and the tag chooses between them: a filetree frame is
    postcard's, as it is everywhere a filetree travels; the error is
    JSON, as every error of the daemon's is; the bare answers carry
    nothing."""
    if isinstance(frame, Filetree):
        return tagged(FILETREE, tree.encode(frame.filetree))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else FORBIDDEN)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own bytes,
    read as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FILETREE:
        return Filetree(filetree=tree.decode(rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == FORBIDDEN:
        return "forbidden"
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
