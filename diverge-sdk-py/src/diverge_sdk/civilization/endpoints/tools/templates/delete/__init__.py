"""Deleting a template by id.

One request, one answer. A client names a template of its own by its id;
the civilization answers that the template is deleted, that no template has
that id, that a tool is made from it or an agent template lists it and it was
left as it is, or that it failed, and the scope finishes. The template's `template` compartment
of the database goes with it, every table in it, and by nothing else.

Split by who SENDS, as everywhere else. A client asks — so the question
is in `client` — and the civilization answers, so the answer is in `server`.
Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
