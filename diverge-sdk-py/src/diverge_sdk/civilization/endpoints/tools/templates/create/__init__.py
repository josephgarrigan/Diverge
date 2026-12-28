"""Making a template.

One request, one answer. A client hands the civilization a template; the
civilization answers with the template's id — the hash of what was handed —
saying whether it was made or already was, or that it failed, and the
scope finishes. Two identical templates are one: a create of one that
exists is not a failure, changes nothing, and answers the same id. A
template made anew after a delete is the one that was deleted: its
creator and its created time are the first create's.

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
