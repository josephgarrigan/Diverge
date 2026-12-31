"""What a begin could not do."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.shared import error as shared_error

__all__ = ["ExecuteError", "ExecuteErrorKind"]

ExecuteErrorKind = Literal["send", "request", "closed", "frame", "unanswered", "misrouted", "response", "refused", "too_large"]
"""Why a begin did not happen, or was not answered."""

_MESSAGES: dict[ExecuteErrorKind, str] = {
    "send": "begin request could not be sent",
    "request": "begin request did not serialize",
    "closed": "the proxy connection ended before the begin was answered",
    "frame": "frame did not decode",
    "unanswered": "the proxy could not serve the begin",
    "misrouted": "a frame that cannot open a begin answered it",
    "response": "the begin's answer did not decode",
    "refused": "the proxy refused the begin",
    "too_large": "what there was to send is over the limit",
}


class ExecuteError(Exception):
    """A begin of an agent container that did not happen, or was not answered.

    `refused` is the proxy's own answer, its words carried as `refusal`:
    the connection had begun already, or the container's server refused
    the arguments. The rest are this end's: the request that would not
    encode (`request`) or send (`send`), the connection gone (`closed`), a
    frame that would not decode (`frame`), a finish with nothing before
    it (`unanswered`), a frame that cannot be the first on a main stream
    (`misrouted`), an answer it cannot read (`response`). `too_large` is the
    proxy's word that what the program registered with, or refused with, is
    over `MAX_VALUE_SIZE`."""

    kind: ExecuteErrorKind
    """Which."""
    refusal: shared_error.Error | None
    """The proxy's own words, on `refused`."""

    def __init__(self, kind: ExecuteErrorKind, refusal: shared_error.Error | None = None) -> None:
        super().__init__(_MESSAGES[kind])
        self.kind = kind
        self.refusal = refusal
