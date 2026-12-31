"""What a server's response frame carries for a filetree."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.filetree import response as tree
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "FRAME", "Filetree", "UnauthorizedWithError", "UnauthorizedWithMessage", "ErrorVariant", "FILETREE", "NOT_FOUND", "UNAUTHORIZED", "UNAUTHORIZED_WITH_ERROR", "UNAUTHORIZED_WITH_MESSAGE", "ERROR", "encode", "decode"]


class Filetree(Strict):
    """One change on the container's tree: the snapshot first, then one
    per change. Tag `0`. As JSON, the tree's frame tagged, as
    `shared.filetree.response.json` writes it:
    `{"filetree":{"type":"snapshot",...}}`."""

    filetree: tree.Frame


class UnauthorizedWithError(Strict):
    """The authorizer gave no answer, so the request was not let
    through; nothing changed. The error says why. Tag `4`."""

    unauthorized_with_error: shared_error.Error


class UnauthorizedWithMessage(Strict):
    """The authorizer refused the request, and says more; nothing
    changed. Its message, as it wrote it. Tag `5`."""

    unauthorized_with_message: str


class ErrorVariant(Strict):
    """A failure. Tag `3`. See `shared.error.Error` for why it says so
    little."""

    error: shared_error.Error


Frame = Filetree | Literal["not_found", "unauthorized"] | UnauthorizedWithError | UnauthorizedWithMessage | ErrorVariant
"""A filetree's answer: one change on the container's tree, no agent is
the one named, unauthorized, or a failure.

A filetree is a stream: a snapshot of the whole container, then one
frame per change, for as long as the scope lives - until the client
cancels, or the agent is deleted - and then the finish; or exactly one
`NotFound`, then the finish; or exactly one
`Unauthorized`, then the finish; or frames and
then exactly one error, then the finish. A payload leads with one byte
saying which - `0` for `Filetree`, `1` for
`NotFound`, `2` for
`Unauthorized`, `4` for
`UnauthorizedWithError`, `5` for
`UnauthorizedWithMessage`, `3` for
`Error` - and the rest is that variant's own bytes: a
`filetree` frame in postcard for the first,
as the provider protocol carries one, nothing for the next two, the
error's JSON for the last.

# The whole container

The tree is the container's root, whole, as the provider sends it.
Every path is from the container's root.

# A failure after frames

`NotFound` is an ANSWER: no agent is the one
named, and nothing was sent. An `Error` is a failure:
the civilization could not watch the container, or could no longer, in its
own words. Frames sent before the failure precede the error; none
follow it.

# Unauthorized

`Unauthorized`,
`UnauthorizedWithMessage` and
`UnauthorizedWithError` are answers
every endpoint has: the authorizer of whoever the request is served
for refused it, saying more or not,
or gave no answer, and nothing was done. Each
comes alone, with nothing before it, then the finish. Nothing is
retried. See `authorizer`.

# As JSON

For a client that prints what the civilization answered: the variant,
snake case, over its payload - `{"found":...}`, `{"error":...}` - and
a bare variant the string alone - `"not_found"`. The wire is the
tag byte and the payload, never this. The filetree frame inside is
written tagged, as `json`
writes it: `{"filetree":{"type":"snapshot",...}}`."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

FILETREE = 0
NOT_FOUND = 1
UNAUTHORIZED = 2
UNAUTHORIZED_WITH_ERROR = 4
UNAUTHORIZED_WITH_MESSAGE = 5
ERROR = 3


def encode(frame: Frame) -> bytes:
    """Two formats, and the tag chooses between them: a filetree frame is
    postcard's, as it is everywhere a filetree travels; the error is
    JSON, as every error of the civilization's is; the bare answers carry
    nothing."""
    if isinstance(frame, Filetree):
        return tagged(FILETREE, tree.encode(frame.filetree))
    if isinstance(frame, UnauthorizedWithError):
        return tagged(UNAUTHORIZED_WITH_ERROR, shared_error.encode(frame.unauthorized_with_error))
    if isinstance(frame, UnauthorizedWithMessage):
        return tagged(UNAUTHORIZED_WITH_MESSAGE, json(frame.unauthorized_with_message))
    if isinstance(frame, ErrorVariant):
        return tagged(ERROR, shared_error.encode(frame.error))
    return tagged(NOT_FOUND if frame == "not_found" else UNAUTHORIZED)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the variant's own bytes,
    read as what the tag promised."""
    tag, rest = split_tag(data)
    if tag == FILETREE:
        return Filetree(filetree=tree.decode(rest))
    if tag == NOT_FOUND:
        return "not_found"
    if tag == UNAUTHORIZED:
        return "unauthorized"
    if tag == UNAUTHORIZED_WITH_ERROR:
        return UnauthorizedWithError(unauthorized_with_error=shared_error.decode(rest))
    if tag == UNAUTHORIZED_WITH_MESSAGE:
        return UnauthorizedWithMessage(unauthorized_with_message=parse(str, rest))
    if tag == ERROR:
        return ErrorVariant(error=shared_error.decode(rest))
    raise DecodeError("unexpected_tag", tag)
