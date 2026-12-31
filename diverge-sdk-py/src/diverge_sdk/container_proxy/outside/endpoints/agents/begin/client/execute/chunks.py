"""The agent's conversation, off the main stream."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.container_proxy.outside.client._main_stream import Item, MainStream, Refusal, StreamFailure
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.credit import Receiver

from ...server.response import frame as response

Event = response.Chunk | Literal["active", "inactive", "too_large"]
"""One thing the conversation says: a chunk of the agent's, within a
loop; `"active"`, a loop began (the agent's server took the message and
is working, and every chunk until the matching `"inactive"` is this
loop's); or `"inactive"`, a loop ended, however it ended, and the agent
is quiet until the next message; or `"too_large"`, one chunk over
`MAX_VALUE_SIZE`, which was not sent, and the conversation goes on. The run scope's `Event`, which this
form is in JSON: the begin's own frame, less the two that come once and
first."""

__all__ = ["Chunks", "ChunksError", "ChunksErrorKind"]

ChunksErrorKind = Literal["closed", "frame", "misrouted", "response", "refused", "too_large"]
"""Why the stream stopped short of the proxy's finish."""

_MESSAGES: dict[ChunksErrorKind, str] = {
    "closed": "the proxy connection ended with the begin scope open",
    "frame": "frame did not decode",
    "misrouted": "a frame that cannot follow begun arrived on the main stream",
    "response": "a response that is not this scope's arrived",
    "refused": "the proxy ended the begin scope with an error",
    "too_large": "what there was to send is over the limit",
}


class ChunksError(Exception):
    """Why the stream stopped short of the proxy's finish: the connection
    went away with the scope still open (`closed`); a frame that would not
    decode (`frame`); a frame that cannot be on a main stream after
    `Begun` (`misrouted`); a response that is not this scope's
    (`response`); or the proxy ending the scope with an error
    (`refused`), carried as `refusal`."""

    kind: ChunksErrorKind
    """Which."""
    refusal: shared_error.Error | None
    """The proxy's own words, on `refused`."""

    def __init__(self, kind: ChunksErrorKind, refusal: shared_error.Error | None = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.refusal = refusal


def _read(payload: bytes) -> Item[Event] | Refusal[shared_error.Error] | Literal["misrouted"]:
    frame = response.decode(payload)
    if isinstance(frame, response.ErrorVariant):
        return Refusal(frame.error)
    if frame == "begun":
        # It comes once, and it came before this stream existed.
        return "misrouted"
    return Item(frame)


def _fail(kind: StreamFailure, refusal: shared_error.Error | None) -> Exception:
    return ChunksError(kind, refusal)


class Chunks(MainStream[Event, shared_error.Error]):
    """Everything the begin scope's main stream says after `Begun`, for
    as long as the connection lives: every chunk the agent produces, and
    the proxy's word before a loop's first chunk and after its last, each
    one `Event`.

    Zero or more events, then either the end (the proxy finished the
    scope, which is the proxy ending) or exactly one `ChunksError` and
    the end. Every error is terminal. There is no timeout: a quiet
    conversation is an agent with nothing to say, or one working. A
    conversation that is not read stalls its sender."""

    __slots__ = ()

    def __init__(self, receiver: Receiver[bytes]) -> None:
        super().__init__(receiver, _read, _fail)
