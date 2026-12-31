"""Getting one tool.

One request, one answer. A client names a tool of its
own by its template and its owner; the civilization answers with the tool
as a list would report it, that no tool of the caller's is the one
named, or that it failed, and the scope finishes. A template that
is none, and an owner the template has no tool under, are each the
`not_found`.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer
is in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
