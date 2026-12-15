"""Getting one tool.

One request, one answer. A client names a tool of its own by
its template and its owner; the daemon answers with the tool as a list
would report it, that no tool of the caller's is the one named,
forbidden, or that it failed, and the scope finishes. A template that is
none, and an owner the template has no tool under, are each the
`not_found`. A tool an agent's record lists from another daemon is
answered too, its owner that daemon.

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
