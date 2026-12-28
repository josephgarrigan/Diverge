"""Getting one agent.

One request, one answer. A client names an agent of its own; the civilization
answers with the agent as a list would report it, that no agent of the
caller's is the one named, forbidden, or that it failed, and the scope
finishes. The agent is named by its name, or by its template and its
index, as `civilization.reference` states.

Split by who SENDS, as everywhere else: the question is in `client`,
the answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
