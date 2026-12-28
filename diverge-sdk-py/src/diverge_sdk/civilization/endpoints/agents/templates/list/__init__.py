"""Listing a caller's agent templates.

A client asks for its templates, narrowed, and the civilization sends every
one it holds under the caller's identity that the request's filter lets
through (by id, by creator, by whether any agent was made from it, by
tags, all or any, by when it was made), one response each, oldest made
first, then the word that the list is whole, and keeps the scope open:
each template added, changed or removed, as templates are made, tagged
and deleted and as the agents made from them come and go, until the
client cancels, the one channel it opens on the scope. Each is the
template by its id, when it was made, its tags, and the template whole.
A count keeps the list to the first that many that match. A caller with
no template that matches is told the list is whole at once, and watched.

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
