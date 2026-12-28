"""Getting one agent template.

One request, one answer. A client names a template of its own; the
civilization answers with the template as a list would report it, that no
template of the caller's is the one named, forbidden, or that it failed,
and the scope finishes. The template is named by its id, its hash.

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
