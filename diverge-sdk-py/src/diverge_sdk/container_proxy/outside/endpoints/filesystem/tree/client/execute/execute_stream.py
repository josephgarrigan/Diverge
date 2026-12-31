"""The container's tree, as a stream."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.container_proxy.outside.client._main_stream import Item, MainStream, Refusal, StreamFailure
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.credit import Receiver

from diverge_sdk.shared.filetree.response import frame as filetree

from ...server.response import frame as response

__all__ = ["ExecuteStream", "ExecuteStreamError", "ExecuteStreamErrorKind"]

ExecuteStreamErrorKind = Literal["closed", "frame", "misrouted", "response", "refused", "too_large"]
"""Why the stream stopped short of the proxy's finish."""

_MESSAGES: dict[ExecuteStreamErrorKind, str] = {
    "closed": "the proxy connection ended with the scope open",
    "frame": "frame did not decode",
    "misrouted": "a frame that cannot be on a main stream arrived",
    "response": "a response that is not this scope's arrived",
    "refused": "the proxy ended the scope with an error",
    "too_large": "what there was to send is over the limit",
}


class ExecuteStreamError(Exception):
    """Why the stream stopped short of the proxy's finish: the connection
    went away with the scope still open (`closed`); a frame that would
    not decode (`frame`); a frame that cannot be on a main stream
    (`misrouted`); a response that is not this scope's (`response`); or
    the tree could not be watched, or is no longer (`refused`), in the proxy's own words, carried as
    `refusal`; or the tree, or one change to it, is over `MAX_VALUE_SIZE`
    (`too_large`)."""

    kind: ExecuteStreamErrorKind
    """Which."""
    refusal: shared_error.Error | None
    """The proxy's own words, on `refused`."""

    def __init__(self, kind: ExecuteStreamErrorKind, refusal: shared_error.Error | None = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.refusal = refusal


def _read(payload: bytes) -> Item[filetree.Frame] | Refusal[shared_error.Error] | Literal["too_large"]:
    frame = response.decode(payload)
    if frame == "too_large":
        return "too_large"
    if isinstance(frame, response.Filetree):
        return Item(frame.filetree)
    return Refusal(frame.error)


def _fail(kind: StreamFailure, refusal: shared_error.Error | None) -> Exception:
    return ExecuteStreamError(kind, refusal)


class ExecuteStream(MainStream[filetree.Frame, shared_error.Error]):
    """What the proxy sends on the scope: a snapshot, then every change, for as long as the scope lives, then the end (the
    proxy's finish) or exactly one error and the end. Every error is
    terminal. There is no timeout: a quiet scope is a scope still
    running. A scope that is not read stalls its sender, and letting go
    of it before its finish (`close`, or leaving an `async for`) sends
    the scope's cancel."""

    __slots__ = ()

    def __init__(self, receiver: Receiver[bytes]) -> None:
        super().__init__(receiver, _read, _fail)
