"""Deleting a provider's record, by its identity: only a disabled one,
and only when no agent, tool or template is pinned to it or mounts its volumes;
its volumes' tags go with it. One request, one answer, and the scope
finishes.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the daemon answers, so the answer is in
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
