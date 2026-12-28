"""Deleting an agent.

One request, one answer. A client names an agent of its own; the civilization
answers that the agent is deleted, that no agent is the one named, that
the agent is active and was left as it is, forbidden, or that it failed,
and the scope finishes. A deleted agent's container is stopped and its
name is free for a `create`. The tools it owns are deleted with it, and
so is each tool it had that nothing else has: see
`civilization.endpoints.tools`.

Split by who SENDS, as everywhere else: the question is in `client`, the
answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
