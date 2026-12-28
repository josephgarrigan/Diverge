"""Disabling a provider: the civilization stops working with it — its dial
stopped, a dial in refused, every connection to it closed, and every run on it
taken down, each run's log keeping `undeployed` with the reason
`provider_disabled`. One request, one answer, and the scope finishes.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the civilization answers, so the answer is in
`server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
