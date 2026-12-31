"""The file's bytes, as a stream."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.container_proxy.outside.client._main_stream import Item, MainStream, Refusal, StreamFailure
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.credit import Receiver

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
    the file was not read, or not all of it (`refused`), in the proxy's own words, carried as
    `refusal`."""

    kind: ExecuteStreamErrorKind
    """Which."""
    refusal: shared_error.Error | None
    """The proxy's own words, on `refused`."""

    def __init__(self, kind: ExecuteStreamErrorKind, refusal: shared_error.Error | None = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.refusal = refusal


def _read(payload: bytes) -> Item[bytes] | Refusal[shared_error.Error]:
    frame = response.decode(payload)
    if isinstance(frame, response.Body):
        return Item(frame.body)
    return Refusal(frame.error)


def _fail(kind: StreamFailure, refusal: shared_error.Error | None) -> Exception:
    return ExecuteStreamError(kind, refusal)


class ExecuteStream(MainStream[bytes, shared_error.Error]):
    """What the proxy sends on the scope: zero or more pieces of the file, in order, then the end (the
    proxy's finish) or exactly one error and the end. Every error is
    terminal. There is no timeout: a quiet scope is a scope still
    running. A scope that is not read stalls its sender, and letting go
    of it before its finish (`close`, or leaving an `async for`) sends
    the scope's cancel."""

    __slots__ = ()

    def __init__(self, receiver: Receiver[bytes]) -> None:
        super().__init__(receiver, _read, _fail)
