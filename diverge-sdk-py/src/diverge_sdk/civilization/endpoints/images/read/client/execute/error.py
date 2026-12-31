"""What the civilization's read scope could not do before it was answered
held."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.shared import error as shared_error

__all__ = ["ExecuteError", "ExecuteErrorKind"]

ExecuteErrorKind = Literal["send", "request", "closed", "frame", "unanswered", "response", "not_found", "unauthorized", "unauthorized_with_error", "unauthorized_with_message", "civilization"]
"""Why a read scope was not held. Six are this end's view of something
going wrong: the request never went out (`send`) or would not serialize
(`request`); the connection ended before anything came back (`closed`);
what came back was not a frame (`frame`); the scope finished without an
answer in it, a request the civilization could not read (`unanswered`); the
response frame did not parse (`response`). The last five are the
civilization speaking: no source it asked can supply the image, and it said
so (`not_found`); the authorizer refused the request, and nothing
was asked (`unauthorized`); it gave no answer
(`unauthorized_with_error`, why the `error`); it refused with a
message (`unauthorized_with_message`, the message the `error`); the civilization
could not answer, and said so (`civilization`, its error the `error`), which
is the absence of an answer where `not_found` is one."""

_MESSAGES: dict[ExecuteErrorKind, str] = {
    "send": "images read request could not be sent",
    "request": "images read request did not serialize",
    "closed": "connection ended before the images read scope answered",
    "frame": "images read answer did not decode",
    "unanswered": "images read scope finished without an answer",
    "response": "images read answer did not parse",
    "not_found": "the civilization cannot supply the image",
    "unauthorized": "the request was not authorized",
    "unauthorized_with_error": "the authorizer gave no answer",
    "unauthorized_with_message": "the request was not authorized",
    "civilization": "the civilization could not answer the images read scope",
}


class ExecuteError(Exception):
    """A read scope that did not come to be held. Everything after the
    held is each ask's to report. The cause, where there is one, is the
    exception's `__cause__`."""

    kind: ExecuteErrorKind
    """Which."""
    error: shared_error.Error
    """The civilization's error, for `civilization`; `None` otherwise."""

    def __init__(self, kind: ExecuteErrorKind, error: shared_error.Error = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.error = error
