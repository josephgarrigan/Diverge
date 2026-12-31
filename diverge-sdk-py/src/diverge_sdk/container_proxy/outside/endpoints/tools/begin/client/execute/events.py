"""The container's activity, off the main stream."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.container_proxy.outside.client._main_stream import Item, MainStream, Refusal, StreamFailure
from diverge_sdk.shared import error as shared_error
from diverge_sdk.wire.credit import Receiver

from ...server.response import frame as response

Event = Literal["active", "inactive"]
"""One thing the activity says: `"active"`, an exchange is in flight where
none was; `"inactive"`, the last in flight has been answered. The run
scope's `Event`."""

__all__ = ["Events", "EventsError", "EventsErrorKind"]

EventsErrorKind = Literal["closed", "frame", "misrouted", "response", "refused", "too_large"]
"""Why the stream stopped short of the proxy's finish."""

_MESSAGES: dict[EventsErrorKind, str] = {
    "closed": "the proxy connection ended with the begin scope open",
    "frame": "frame did not decode",
    "misrouted": "a frame that cannot follow begun arrived on the main stream",
    "response": "a response that is not this scope's arrived",
    "refused": "the proxy ended the begin scope with an error",
    "too_large": "what there was to send is over the limit",
}


class EventsError(Exception):
    """Why the stream stopped short of the proxy's finish: the connection
    went away with the scope still open (`closed`); a frame that would not
    decode (`frame`); a frame that cannot be on a main stream after
    `Begun` (`misrouted`); a response that is not this scope's
    (`response`); or the proxy ending the scope with an error
    (`refused`), carried as `refusal`."""

    kind: EventsErrorKind
    """Which."""
    refusal: shared_error.Error | None
    """The proxy's own words, on `refused`."""

    def __init__(self, kind: EventsErrorKind, refusal: shared_error.Error | None = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.refusal = refusal


def _read(payload: bytes) -> Item[Event] | Refusal[shared_error.Error] | Literal["misrouted", "too_large"]:
    frame = response.decode(payload)
    if frame == "too_large":
        return "too_large"
    if isinstance(frame, str):
        return Item(frame)
    if isinstance(frame, response.ErrorVariant):
        return Refusal(frame.error)
    # `Begun` comes once, and it came before this stream existed.
    return "misrouted"


def _fail(kind: StreamFailure, refusal: shared_error.Error | None) -> Exception:
    return EventsError(kind, refusal)


class Events(MainStream[Event, shared_error.Error]):
    """Everything the begin scope's main stream says after `Begun`, for
    as long as the connection lives: the proxy's word whenever an
    exchange is in flight where none was, and whenever the last in flight
    has been answered, each one `Event`.

    Zero or more events, then either the end (the proxy finished the
    scope, which is the proxy ending) or exactly one `EventsError` and the
    end. Every error is terminal. Told apart so that a proxy that finished
    is not mistaken for a connection that died. There is no timeout: a
    quiet stream is a container idle, or one serving. Activity that is not
    read stalls its sender, and the begin's end is never heard."""

    __slots__ = ()

    def __init__(self, receiver: Receiver[bytes]) -> None:
        super().__init__(receiver, _read, _fail)
