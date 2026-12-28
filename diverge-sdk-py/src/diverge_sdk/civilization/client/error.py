"""Why an exchange did not get its answer."""

from __future__ import annotations

from typing import Literal

__all__ = [
    "OpenError",
    "OpenErrorKind",
    "StreamError",
    "StreamErrorKind",
    "OneShotError",
    "OneShotErrorKind",
]

OpenErrorKind = Literal["send", "request"]
"""Why a scope could not be opened."""


class OpenError(Exception):
    """A scope that did not open. Before a frame is read only two things
    can go wrong: the request would not encode (`request`), or the frame
    would not send (`send`, a `SendError` its cause)."""

    kind: OpenErrorKind
    """Which."""

    def __init__(self, kind: OpenErrorKind) -> None:
        super().__init__("the request never went out" if kind == "send" else "the request did not serialize")
        self.kind = kind


StreamErrorKind = Literal["closed", "frame", "misrouted", "response"]
"""Why a stream stopped short of the civilization's finish."""

_STREAM: dict[StreamErrorKind, str] = {
    "closed": "the connection ended with the scope open",
    "frame": "frame did not decode",
    "misrouted": "a frame that cannot be on a main stream arrived",
    "response": "a response did not parse",
}


class StreamError(Exception):
    """Why a stream stopped short of the civilization's finish: the connection
    went away with the scope still open; a frame that would not decode; a
    frame that cannot be on a main stream; or a response that is not
    this scope's."""

    kind: StreamErrorKind
    """Which."""

    def __init__(self, kind: StreamErrorKind) -> None:
        super().__init__(_STREAM[kind])
        self.kind = kind


OneShotErrorKind = Literal["send", "request", "closed", "frame", "unanswered", "misrouted", "response"]
"""Why a one-answer exchange got no answer."""

_ONE_SHOT: dict[OneShotErrorKind, str] = {
    "send": "the request never went out",
    "request": "the request did not serialize",
    "closed": "the connection ended before the civilization answered",
    "frame": "the answer did not decode",
    "unanswered": "the civilization finished the scope without an answer",
    "misrouted": "a frame that cannot open an answer arrived",
    "response": "the answer did not parse",
}


class OneShotError(Exception):
    """A one-answer exchange that produced no answer: `one_shot.Error`,
    by the Rust's name. Every one is this end's view of the machinery
    failing; none is the civilization refusing: a refusal is an answer, and
    comes back as the response frame."""

    kind: OneShotErrorKind
    """Which."""

    def __init__(self, kind: OneShotErrorKind) -> None:
        super().__init__(_ONE_SHOT[kind])
        self.kind = kind
