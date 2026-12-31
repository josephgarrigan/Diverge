"""A frontend request's output, as a stream."""

from __future__ import annotations

from typing import Literal, Never

from diverge_sdk.container_proxy.outside.client._main_stream import Item, MainStream, StreamFailure
from diverge_sdk.wire.credit import Receiver

from diverge_sdk.shared.containers.frontend.output import Owned, decode

__all__ = ["ExecuteStream", "ExecuteStreamError", "ExecuteStreamErrorKind"]

ExecuteStreamErrorKind = Literal["closed", "frame", "misrouted", "response"]
"""Why the stream stopped without its finish."""

_MESSAGES: dict[ExecuteStreamErrorKind, str] = {
    "closed": "the proxy connection ended with the scope open",
    "frame": "frame did not decode",
    "misrouted": "a frame that cannot be on a main stream arrived",
    "response": "a frame of the answer's stream did not decode",
}


class ExecuteStreamError(Exception):
    """A frontend request's stream that stopped without its finish: the connection
    ended with the scope open, the container stopped (`closed`); what
    came back was not a frame (`frame`); a frame that does not belong on
    a main stream (`misrouted`); or a frame of the answer's stream did not decode
    (`response`)."""

    kind: ExecuteStreamErrorKind
    """Which."""

    def __init__(self, kind: ExecuteStreamErrorKind) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind


def _fail(kind: StreamFailure, refusal: None) -> Exception:
    del refusal
    return ExecuteStreamError("response" if kind in ("refused", "too_large") else kind)


class ExecuteStream(MainStream[Owned, Never]):
    """The answer's frames, in order, as `shared.containers.frontend` states them, an
    `ErrorVariant` among them; it ends at the scope's finish. A scope that is not
    read stalls the response it reads, and letting go of it before its finish (`close`,
    or leaving an `async for`) sends the cancel."""

    __slots__ = ()

    def __init__(self, receiver: Receiver[bytes]) -> None:
        super().__init__(receiver, lambda payload: Item(decode(payload)), _fail)
