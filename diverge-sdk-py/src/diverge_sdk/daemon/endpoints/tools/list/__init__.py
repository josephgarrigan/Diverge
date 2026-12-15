"""Listing a caller's tools.

A client asks for its tools, narrowed, and the daemon sends every one it
holds under the caller's identity that the request's filter lets through
(by template, by owner, by creator, by mode, by scope, by whether any
agent declares it, by whether any lists it, by the agents that have it,
by whether it runs, by tags, all or any, by when it was made), one
response each, oldest made first, then the word that the list is whole,
and keeps the scope open: each tool added, changed or removed, as agents
come to have tools and have them no more, as tools are tagged, and as
their containers start and stop, until the client cancels, the one
channel it opens on the scope. Each is the tool by its template and its
owner, when it was made, who made it, its tags, the template whole, the
agents that have it, each with how (declared, and when it last was,
listed, or both), and its run, if its container is up. A tool an agent's
record lists from another daemon is listed as well, its owner that
daemon. A count keeps the list to the first that many that match. A
request that says nothing is every tool. A caller with no tool that
matches is told the list is whole at once, and watched.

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
