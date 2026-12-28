"""Deleting an agent template by id.

One request, one answer. A client names a template of its own by its id;
the civilization answers that the template is deleted, that no template has
that id, that an agent was made from it and it was left as it is,
forbidden, or that it failed, and the scope finishes.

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
